use std::collections::BTreeMap;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use taiga_mcp::TaigaServer;
use taiga_mcp::config::Config;
use taiga_mcp::mcp::params::ProjectsListParams;

fn config(base_url: &str) -> Config {
    let map = BTreeMap::from([
        ("TAIGA_URL".to_string(), base_url.to_string()),
        ("TAIGA_USERNAME".to_string(), "user".to_string()),
        ("TAIGA_PASSWORD".to_string(), "secret".to_string()),
    ]);
    Config::from_map(&map).expect("valid config")
}

async fn fixture() -> (MockServer, TaigaServer) {
    let mock = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/auth"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "auth_token": "token",
            "refresh": "refresh"
        })))
        .mount(&mock)
        .await;
    let server = TaigaServer::new(config(&mock.uri())).expect("server");
    (mock, server)
}

fn text(result: &CallToolResult) -> String {
    result
        .content
        .first()
        .and_then(|content| content.as_text())
        .map(|text| text.text.clone())
        .unwrap_or_default()
}

fn json_body(result: &CallToolResult) -> Value {
    serde_json::from_str(&text(result)).expect("JSON response")
}

#[tokio::test]
async fn paginated_list_uses_data_and_pagination_envelope() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/projects"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-paginated", "true")
                .insert_header("x-paginated-by", "30")
                .insert_header("x-pagination-count", "1")
                .insert_header("x-pagination-current", "1")
                .set_body_json(json!([{"id": 1}])),
        )
        .mount(&mock)
        .await;

    let result = server
        .projects_list(Parameters(ProjectsListParams::default()))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    let body = json_body(&result);
    assert_eq!(body["data"], json!([{"id": 1}]));
    assert!(body["pagination"].is_object());
}

#[tokio::test]
async fn list_without_pagination_metadata_returns_bare_array() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/projects"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 2}])))
        .mount(&mock)
        .await;

    let result = server
        .projects_list(Parameters(ProjectsListParams::default()))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert_eq!(json_body(&result), json!([{"id": 2}]));
}

#[tokio::test]
async fn list_all_returns_bare_array() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/projects"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("x-paginated", "true")
                .insert_header("x-paginated-by", "30")
                .insert_header("x-pagination-count", "1")
                .insert_header("x-pagination-current", "1")
                .set_body_json(json!([{"id": 3}])),
        )
        .mount(&mock)
        .await;

    let result = server
        .projects_list(Parameters(ProjectsListParams {
            all: Some(true),
            ..ProjectsListParams::default()
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert_eq!(json_body(&result), json!([{"id": 3}]));
}
