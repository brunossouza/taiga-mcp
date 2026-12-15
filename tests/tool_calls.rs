//! Exercises each named MCP tool against a simulated Taiga API.

use std::collections::{BTreeMap, BTreeSet};
use std::process::Stdio;
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use wiremock::matchers::{body_partial_json, body_string_contains, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use taiga_mcp::tools::{CORE_TOOLS, EXTRA_TOOLS};

#[path = "tool_calls/cases.rs"]
mod cases;

#[derive(Deserialize)]
struct Case {
    name: String,
    method: String,
    path: String,
    arguments: Value,
    #[serde(default)]
    query: BTreeMap<String, String>,
    body: Option<Value>,
    #[serde(default)]
    multipart: Vec<String>,
}

async fn write_line(stdin: &mut tokio::process::ChildStdin, value: &Value) {
    stdin
        .write_all(format!("{value}\n").as_bytes())
        .await
        .expect("write MCP request");
    stdin.flush().await.expect("flush MCP request");
}

async fn response(
    lines: &mut tokio::io::Lines<BufReader<tokio::process::ChildStdout>>,
    id: u64,
) -> Value {
    loop {
        let line = tokio::time::timeout(Duration::from_secs(15), lines.next_line())
            .await
            .expect("MCP response timed out")
            .expect("read MCP response")
            .expect("MCP server exited");
        let message: Value = serde_json::from_str(&line).expect("valid MCP JSON");
        if message["id"] == id {
            return message;
        }
    }
}

#[tokio::test]
async fn every_named_tool_calls_the_expected_endpoint() {
    let cases: Vec<Case> = serde_json::from_str(cases::CASES).expect("valid tool cases");
    let names: BTreeSet<&str> = cases.iter().map(|case| case.name.as_str()).collect();
    let expected: BTreeSet<&str> = CORE_TOOLS.iter().chain(EXTRA_TOOLS).copied().collect();
    assert_eq!(names.len(), cases.len(), "duplicate tool cases");
    assert_eq!(names, expected, "tool cases must cover the entire catalog");

    let mock = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/auth"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "auth_token": "token",
            "refresh": "refresh"
        })))
        .mount(&mock)
        .await;

    let mut child = Command::new(env!("CARGO_BIN_EXE_taiga-mcp"))
        .env_clear()
        .env("TAIGA_URL", mock.uri())
        .env("TAIGA_USERNAME", "user")
        .env("TAIGA_PASSWORD", "secret")
        .env("TAIGA_ENABLE_DESTRUCTIVE", "true")
        .env("TAIGA_READ_ONLY", "false")
        .env("TAIGA_LOG_LEVEL", "error")
        .env("TAIGA_MAX_RETRIES", "0")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("spawn MCP server");
    let mut stdin = child.stdin.take().expect("stdin");
    let mut lines = BufReader::new(child.stdout.take().expect("stdout")).lines();

    write_line(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0", "id": 1, "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": {"name": "tool-tests", "version": "0"}
            }
        }),
    )
    .await;
    assert!(response(&mut lines, 1).await.get("result").is_some());
    write_line(
        &mut stdin,
        &json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    )
    .await;

    for (index, case) in cases.iter().enumerate() {
        let mut endpoint = Mock::given(method(case.method.as_str())).and(path(&case.path));
        for (key, value) in &case.query {
            endpoint = endpoint.and(query_param(key, value));
        }
        if let Some(body) = &case.body {
            endpoint = endpoint.and(body_partial_json(body));
        }
        for fragment in &case.multipart {
            endpoint = endpoint.and(body_string_contains(fragment));
        }
        let response_template = if case.method == "DELETE" {
            ResponseTemplate::new(204)
        } else {
            ResponseTemplate::new(200).set_body_json(json!({"marker": "taiga-ok"}))
        };
        let guard = endpoint
            .respond_with(response_template)
            .expect(1)
            .mount_as_scoped(&mock)
            .await;
        let id = index as u64 + 2;
        write_line(
            &mut stdin,
            &json!({
                "jsonrpc": "2.0", "id": id, "method": "tools/call",
                "params": {"name": case.name, "arguments": case.arguments}
            }),
        )
        .await;
        let result = response(&mut lines, id).await;
        assert!(
            result.get("error").is_none() && result["result"]["isError"] != true,
            "{} failed: {result}",
            case.name
        );
        let text = result["result"]["content"][0]["text"]
            .as_str()
            .expect("tool response text");
        let expected_text = match case.method.as_str() {
            "DELETE" if case.name.ends_with("_delete") => "deleted successfully",
            "DELETE" => "User story removed from epic.",
            _ => "taiga-ok",
        };
        assert!(text.contains(expected_text), "{}: {text}", case.name);
        drop(guard);
    }

    let legacy_guard = Mock::given(method("GET"))
        .and(path("/api/v1/projects"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"marker": "legacy-ok"})))
        .expect(1)
        .mount_as_scoped(&mock)
        .await;
    let legacy_id = cases.len() as u64 + 2;
    write_line(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0", "id": legacy_id, "method": "tools/call",
            "params": {"name": "taiga_projects_list", "arguments": {}}
        }),
    )
    .await;
    let legacy_result = response(&mut lines, legacy_id).await;
    assert!(
        legacy_result.get("error").is_none() && legacy_result["result"]["isError"] != true,
        "legacy alias failed: {legacy_result}"
    );
    assert!(
        legacy_result["result"]["content"][0]["text"]
            .as_str()
            .is_some_and(|text| text.contains("legacy-ok"))
    );
    drop(legacy_guard);

    drop(stdin);
    let status = tokio::time::timeout(Duration::from_secs(5), child.wait())
        .await
        .expect("server shutdown timed out")
        .expect("wait for server");
    assert!(status.success());
}
