use std::collections::BTreeMap;
use std::net::SocketAddr;

use serde_json::{Value, json};

use taiga_mcp::TaigaServer;
use taiga_mcp::config::Config;
use taiga_mcp::mcp::http;

fn test_server() -> TaigaServer {
    let map = BTreeMap::from([
        ("TAIGA_URL".to_string(), "https://taiga.invalid".to_string()),
        ("TAIGA_USERNAME".to_string(), "user".to_string()),
        ("TAIGA_PASSWORD".to_string(), "secret".to_string()),
    ]);
    TaigaServer::new(Config::from_map(&map).unwrap()).unwrap()
}

async fn spawn_http() -> (SocketAddr, tokio::task::JoinHandle<()>) {
    let app = http::http_router(
        test_server(),
        http::build_config(
            vec!["localhost".to_string(), "127.0.0.1".to_string()],
            1 << 20,
        )
        .with_json_response(true),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (address, handle)
}

/// Accepts both plain JSON and SSE-framed JSON-RPC payloads.
fn parse_json_or_sse(text: &str) -> Value {
    for line in text.lines() {
        if let Some(data) = line.strip_prefix("data:")
            && let Ok(value) = serde_json::from_str::<Value>(data.trim())
        {
            return value;
        }
    }
    serde_json::from_str(text).expect("expected JSON or SSE payload")
}

fn initialize_body() -> Value {
    json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "initialize",
        "params": {
            "protocolVersion": "2025-11-25",
            "capabilities": {},
            "clientInfo": { "name": "http-test", "version": "0" }
        }
    })
}

#[tokio::test]
async fn serves_mcp_over_streamable_http() {
    let (address, handle) = spawn_http().await;
    let client = reqwest::Client::new();
    let url = format!("http://{address}/mcp");

    let response = client
        .post(&url)
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .json(&initialize_body())
        .send()
        .await
        .expect("initialize request");
    assert!(
        response.status().is_success(),
        "initialize failed: {}",
        response.status()
    );
    let session = response
        .headers()
        .get("mcp-session-id")
        .expect("mcp-session-id header")
        .to_str()
        .unwrap()
        .to_string();
    let body = parse_json_or_sse(&response.text().await.unwrap());
    assert_eq!(body["result"]["serverInfo"]["name"], "taiga-mcp");

    let initialized = client
        .post(&url)
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .header("mcp-session-id", &session)
        .json(&json!({"jsonrpc": "2.0", "method": "notifications/initialized"}))
        .send()
        .await
        .expect("initialized notification");
    assert!(
        initialized.status().is_success(),
        "initialized notification failed: {} {}",
        initialized.status(),
        initialized.text().await.unwrap_or_default()
    );

    let list = client
        .post(&url)
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .header("mcp-session-id", &session)
        .json(&json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}))
        .send()
        .await
        .expect("tools/list request");
    assert!(list.status().is_success());
    let text = list.text().await.unwrap();
    assert!(
        text.contains("projects_list"),
        "tools/list did not include the project tools: {text}"
    );

    let legacy_call = client
        .post(&url)
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .header("mcp-session-id", &session)
        .json(&json!({
            "jsonrpc": "2.0", "id": 3, "method": "tools/call",
            "params": {"name": "taiga_projects_list", "arguments": {}}
        }))
        .send()
        .await
        .expect("legacy tools/call request");
    let result = parse_json_or_sse(&legacy_call.text().await.unwrap());
    assert!(
        result.get("error").is_some() || result["result"]["isError"] == true,
        "legacy alias should be rejected: {result}"
    );

    handle.abort();
}

#[tokio::test]
async fn rejects_forged_host_header() {
    let (address, handle) = spawn_http().await;
    let client = reqwest::Client::new();
    let url = format!("http://{address}/mcp");

    let response = client
        .post(&url)
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .header("host", "evil.example.com")
        .json(&initialize_body())
        .send()
        .await
        .expect("initialize request");
    assert!(
        !response.status().is_success(),
        "forged Host header was accepted: {}",
        response.status()
    );

    handle.abort();
}

#[tokio::test]
async fn rejects_browser_origin_header() {
    let (address, handle) = spawn_http().await;
    let client = reqwest::Client::new();
    let url = format!("http://{address}/mcp");

    let response = client
        .post(&url)
        .header("content-type", "application/json")
        .header("accept", "application/json, text/event-stream")
        .header("origin", "https://evil.example")
        .json(&initialize_body())
        .send()
        .await
        .expect("initialize request");
    assert!(
        !response.status().is_success(),
        "request with browser Origin was accepted: {}",
        response.status()
    );

    handle.abort();
}
