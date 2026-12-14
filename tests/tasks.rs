use std::collections::BTreeMap;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use serde_json::json;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use taiga_mcp::TaigaServer;
use taiga_mcp::config::Config;
use taiga_mcp::mcp::params::{TaskBulkCreateParams, TaskCreateParams};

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
async fn tasks_create_omits_unset_fields() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/tasks"))
        .and(body_json(json!({
            "project": 24,
            "subject": "tarefa",
            "description": "detalhes",
            "user_story": 6260,
            "status": 69,
            "assigned_to": 13,
            "milestone": 184
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 1})))
        .mount(&mock)
        .await;

    let result = server
        .tasks_create(Parameters(TaskCreateParams {
            project: 24,
            subject: "tarefa".to_string(),
            description: Some("detalhes".to_string()),
            user_story: Some(6260),
            status: Some(69),
            assigned_to: Some(13),
            milestone: Some(184),
            tags: None,
            is_blocked: None,
            blocked_note: None,
            is_iocaine: None,
            external_reference: None,
            us_order: None,
            taskboard_order: None,
            watchers: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn tasks_bulk_create_maps_user_story_id_to_us_id() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/tasks/bulk_create"))
        .and(body_json(json!({
            "project_id": 24,
            "bulk_tasks": "A\nB",
            "status_id": 69,
            "milestone_id": 184,
            "us_id": 6260
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 1}])))
        .mount(&mock)
        .await;

    let result = server
        .tasks_bulk_create(Parameters(TaskBulkCreateParams {
            project_id: 24,
            bulk_tasks: "A\nB".to_string(),
            status_id: Some(69),
            milestone_id: Some(184),
            user_story_id: Some(6260),
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn tasks_bulk_create_omits_unset_fields() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/tasks/bulk_create"))
        .and(body_json(json!({
            "project_id": 24,
            "bulk_tasks": "A"
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 1}])))
        .mount(&mock)
        .await;

    let result = server
        .tasks_bulk_create(Parameters(TaskBulkCreateParams {
            project_id: 24,
            bulk_tasks: "A".to_string(),
            status_id: None,
            milestone_id: None,
            user_story_id: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn tasks_bulk_create_surfaces_taiga_validation_error() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/tasks/bulk_create"))
        .respond_with(
            ResponseTemplate::new(400)
                .set_body_json(json!({"milestone_id": ["This field is required."]})),
        )
        .mount(&mock)
        .await;

    let result = server
        .tasks_bulk_create(Parameters(TaskBulkCreateParams {
            project_id: 24,
            bulk_tasks: "A".to_string(),
            status_id: None,
            milestone_id: None,
            user_story_id: None,
        }))
        .await;
    assert_eq!(result.is_error, Some(true));
    assert!(
        text(&result).contains("milestone_id"),
        "unexpected error: {}",
        text(&result)
    );
}
