use std::collections::BTreeMap;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use serde_json::json;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use taiga_mcp::TaigaServer;
use taiga_mcp::config::Config;
use taiga_mcp::mcp::params::{
    UserStoryBulkKanbanOrderParams, UserStoryBulkOrderParams, UserStoryBulkSprintOrderParams,
    UserStoryCreateParams,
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
async fn backlog_order_sends_bulk_userstories() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/userstories/bulk_update_backlog_order"))
        .and(body_json(json!({
            "project_id": 1,
            "bulk_userstories": [10, 11],
            "milestone_id": 3,
            "after_userstory_id": 11
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
        .mount(&mock)
        .await;

    let result = server
        .userstories_bulk_update_backlog_order(Parameters(UserStoryBulkOrderParams {
            project_id: 1,
            bulk_userstories: vec![10, 11],
            milestone_id: Some(3),
            after_userstory_id: Some(11),
            before_userstory_id: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn kanban_order_sends_status_and_bulk_userstories() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/userstories/bulk_update_kanban_order"))
        .and(body_json(json!({
            "project_id": 1,
            "status_id": 2,
            "bulk_userstories": [10, 11],
            "before_userstory_id": 7
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
        .mount(&mock)
        .await;

    let result = server
        .userstories_bulk_update_kanban_order(Parameters(UserStoryBulkKanbanOrderParams {
            project_id: 1,
            status_id: 2,
            bulk_userstories: vec![10, 11],
            swimlane_id: None,
            after_userstory_id: None,
            before_userstory_id: Some(7),
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn sprint_order_uses_backlog_endpoint_with_milestone() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/userstories/bulk_update_backlog_order"))
        .and(body_json(json!({
            "project_id": 1,
            "milestone_id": 3,
            "bulk_userstories": [10, 11]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"ok": true})))
        .mount(&mock)
        .await;

    let result = server
        .userstories_bulk_update_sprint_order(Parameters(UserStoryBulkSprintOrderParams {
            project_id: 1,
            milestone_id: 3,
            bulk_userstories: vec![10, 11],
            after_userstory_id: None,
            before_userstory_id: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn userstory_create_applies_watchers_with_patch() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/userstories"))
        .and(body_json(json!({
            "project": 1,
            "subject": "Com watchers"
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 21, "version": 1})))
        .mount(&mock)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/api/v1/userstories/21"))
        .and(body_json(json!({"version": 1, "watchers": [14]})))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"id": 21, "version": 2, "watchers": [14]})),
        )
        .mount(&mock)
        .await;

    let result = server
        .userstories_create(Parameters(UserStoryCreateParams {
            project: 1,
            subject: "Com watchers".to_string(),
            description: None,
            status: None,
            assigned_to: None,
            milestone: None,
            tags: None,
            points: None,
            is_blocked: None,
            blocked_note: None,
            client_requirement: None,
            team_requirement: None,
            external_reference: None,
            sprint_order: None,
            backlog_order: None,
            kanban_order: None,
            watchers: Some(vec![14]),
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("14"));
}
