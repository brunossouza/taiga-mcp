use std::collections::BTreeMap;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use serde_json::json;
use wiremock::matchers::{body_partial_json, body_string_contains, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use taiga_mcp::TaigaServer;
use taiga_mcp::config::Config;
use taiga_mcp::mcp::params::{
    ExportParams, HistoryCommentCreateParams, HistoryCommentParams, HistoryEntity, HistoryParams,
    IdParams, ImportParams, ProjectTagDeleteParams, WebhookCreateParams, WebhookLogListParams,
};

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

#[tokio::test]
async fn reads_wiki_history() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/history/wiki/8"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": "e1"}])))
        .mount(&mock)
        .await;

    let result = server
        .history_get(Parameters(HistoryParams {
            entity: HistoryEntity::Wiki,
            id: 8,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn adds_comment_with_version() {
    let (mock, server) = fixture().await;
    Mock::given(method("PATCH"))
        .and(path("/api/v1/tasks/5"))
        .and(body_partial_json(
            json!({"comment": "looks good", "version": 2}),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 5})))
        .mount(&mock)
        .await;

    let result = server
        .history_comment_create(Parameters(HistoryCommentCreateParams {
            entity: HistoryEntity::Task,
            id: 5,
            comment: "looks good".to_string(),
            version: 2,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn deletes_comment_via_query_id() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/history/issue/3/delete_comment"))
        .and(query_param("id", "abc-123"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock)
        .await;

    let result = server
        .history_comment_delete(Parameters(HistoryCommentParams {
            entity: HistoryEntity::Issue,
            id: 3,
            comment_id: "abc-123".to_string(),
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("deleted"));
}

#[tokio::test]
async fn creates_webhook() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/webhooks"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 2})))
        .mount(&mock)
        .await;

    let result = server
        .webhooks_create(Parameters(WebhookCreateParams {
            project: 1,
            name: "ci".to_string(),
            url: "https://example.com/hook".to_string(),
            key: "secret".to_string(),
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn lists_webhook_logs() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/webhooklogs"))
        .and(query_param("webhook", "2"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 7}])))
        .mount(&mock)
        .await;

    let result = server
        .webhooklogs_list(Parameters(WebhookLogListParams {
            webhook: Some(2),
            page: None,
            page_size: None,
            all: None,
            filters: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn resends_webhook_log() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/webhooklogs/7/resend"))
        .respond_with(ResponseTemplate::new(202))
        .mount(&mock)
        .await;

    let result = server
        .webhooklogs_resend(Parameters(IdParams { id: 7 }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn exports_project() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/exporter/1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"name": "Demo"})))
        .mount(&mock)
        .await;

    let result = server
        .project_export(Parameters(ExportParams { id: 1 }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("Demo"));
}

#[tokio::test]
async fn imports_project_dump() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/importer/load_dump"))
        .and(body_string_contains("name=\"dump\""))
        .and(body_string_contains("filename=\"dump.json\""))
        .and(body_string_contains("{\"project\":{\"name\":\"Demo\"}}"))
        .respond_with(ResponseTemplate::new(202).set_body_json(json!({"task_id": "t1"})))
        .mount(&mock)
        .await;

    let result = server
        .project_import(Parameters(ImportParams {
            dump: json!({"project": {"name": "Demo"}}),
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn project_delete_tag_requires_destructive_opt_in() {
    let (_mock, server) = fixture().await;
    let result = server
        .projects_delete_tag(Parameters(ProjectTagDeleteParams {
            id: 1,
            tag: "legacy".to_string(),
        }))
        .await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("TAIGA_ENABLE_DESTRUCTIVE"));
}

#[tokio::test]
async fn webhook_delete_requires_destructive_opt_in() {
    let (_mock, server) = fixture().await;
    let result = server.webhooks_delete(Parameters(IdParams { id: 2 })).await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("TAIGA_ENABLE_DESTRUCTIVE"));
}
