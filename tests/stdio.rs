//! MCP conformance over the stdio transport, exercising the real binary.

use std::process::Stdio;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;

async fn write_line(stdin: &mut tokio::process::ChildStdin, value: &Value) {
    stdin
        .write_all(format!("{value}\n").as_bytes())
        .await
        .expect("write to stdin");
    stdin.flush().await.expect("flush stdin");
}

async fn next_message(
    lines: &mut tokio::io::Lines<BufReader<tokio::process::ChildStdout>>,
) -> Option<Value> {
    let line = tokio::time::timeout(Duration::from_secs(15), lines.next_line())
        .await
        .expect("timed out reading stdout")
        .expect("read stdout")?;
    Some(serde_json::from_str(&line).expect("stdout is newline-delimited JSON"))
}

#[tokio::test]
async fn stdio_handshake_and_tools_list() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_taiga-mcp"))
        .env("TAIGA_URL", "https://taiga.invalid")
        .env("TAIGA_USERNAME", "user")
        .env("TAIGA_PASSWORD", "secret")
        .env("TAIGA_LOG_LEVEL", "error")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true)
        .spawn()
        .expect("spawn taiga-mcp");

    let mut stdin = child.stdin.take().expect("stdin");
    let stdout = child.stdout.take().expect("stdout");
    let mut lines = BufReader::new(stdout).lines();

    write_line(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2025-11-25",
                "capabilities": {},
                "clientInfo": { "name": "conformance", "version": "0" }
            }
        }),
    )
    .await;

    let initialize = next_message(&mut lines).await.expect("initialize response");
    assert_eq!(initialize["id"], 1);
    assert_eq!(initialize["result"]["serverInfo"]["name"], "taiga-mcp");
    assert!(
        initialize["result"]["instructions"]
            .as_str()
            .is_some_and(|instructions| instructions.contains("version")),
        "server instructions should mention optimistic concurrency"
    );

    write_line(
        &mut stdin,
        &json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
    )
    .await;
    write_line(
        &mut stdin,
        &json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
    )
    .await;

    let tools = loop {
        let message = next_message(&mut lines).await.expect("tools/list response");
        if message["id"] == 2 {
            break message["result"]["tools"]
                .as_array()
                .expect("tools array")
                .clone();
        }
    };

    assert_eq!(tools.len(), 189);
    assert!(
        tools
            .iter()
            .any(|tool| tool["name"] == "taiga_projects_list")
    );
    assert!(tools.iter().any(|tool| tool["name"] == "taiga_search"));
    for tool in &tools {
        for hint in [
            "readOnlyHint",
            "destructiveHint",
            "idempotentHint",
            "openWorldHint",
        ] {
            assert!(
                tool["annotations"][hint].is_boolean(),
                "{} is missing boolean {hint}",
                tool["name"]
            );
        }
    }

    write_line(
        &mut stdin,
        &json!({
            "jsonrpc": "2.0",
            "id": 3,
            "method": "tools/call",
            "params": {
                "name": "taiga_projects_list",
                "arguments": {}
            }
        }),
    )
    .await;

    let call = loop {
        let message = next_message(&mut lines).await.expect("tools/call response");
        if message["id"] == 3 {
            break message;
        }
    };
    // No Taiga instance is reachable: the call must surface a tool-level error.
    assert_eq!(call["result"]["isError"], true);

    drop(stdin);
    let _ = tokio::time::timeout(Duration::from_secs(5), child.wait()).await;
}
