use std::collections::BTreeMap;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use serde_json::json;
use wiremock::matchers::{body_json, method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use taiga_mcp::TaigaServer;
use taiga_mcp::config::Config;
use taiga_mcp::mcp::params::{TaskUpdateParams, UserStoryUpdateParams, WikiUpdateParams};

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
async fn userstories_update_sends_only_provided_fields() {
    let (mock, server) = fixture().await;
    Mock::given(method("PATCH"))
        .and(path("/api/v1/userstories/42"))
        .and(body_json(json!({"subject": "x", "version": 1})))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"id": 42, "subject": "x", "version": 2})),
        )
        .mount(&mock)
        .await;

    let result = server
        .userstories_update(Parameters(UserStoryUpdateParams {
            id: 42,
            version: 1,
            subject: Some("x".to_string()),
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
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn userstories_update_sends_points_by_role() {
    let (mock, server) = fixture().await;
    Mock::given(method("PATCH"))
        .and(path("/api/v1/userstories/9"))
        .and(body_json(json!({"version": 1, "points": {"1": 4}})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 9, "version": 2})))
        .mount(&mock)
        .await;

    let result = server
        .userstories_update(Parameters(UserStoryUpdateParams {
            id: 9,
            version: 1,
            subject: None,
            description: None,
            status: None,
            assigned_to: None,
            milestone: None,
            tags: None,
            points: Some(BTreeMap::from([("1".to_string(), 4)])),
            is_blocked: None,
            blocked_note: None,
            client_requirement: None,
            team_requirement: None,
            external_reference: None,
            sprint_order: None,
            backlog_order: None,
            kanban_order: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn tasks_update_preserves_explicit_values() {
    let (mock, server) = fixture().await;
    Mock::given(method("PATCH"))
        .and(path("/api/v1/tasks/7"))
        .and(body_json(json!({
            "version": 3,
            "subject": "new subject",
            "assigned_to": 9,
            "tags": ["api", "urgent"],
            "is_blocked": false
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 7, "version": 4})))
        .mount(&mock)
        .await;

    let result = server
        .tasks_update(Parameters(TaskUpdateParams {
            id: 7,
            version: 3,
            subject: Some("new subject".to_string()),
            description: None,
            user_story: None,
            status: None,
            assigned_to: Some(9),
            milestone: None,
            tags: Some(vec!["api".to_string(), "urgent".to_string()]),
            is_blocked: Some(false),
            blocked_note: None,
            is_iocaine: None,
            external_reference: None,
            us_order: None,
            taskboard_order: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn wiki_update_sends_only_provided_fields() {
    let (mock, server) = fixture().await;
    Mock::given(method("PATCH"))
        .and(path("/api/v1/wiki/8"))
        .and(body_json(json!({"content": "# hi", "version": 2})))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 8, "version": 3})))
        .mount(&mock)
        .await;

    let result = server
        .wiki_update(Parameters(WikiUpdateParams {
            id: 8,
            version: 2,
            content: Some("# hi".to_string()),
            slug: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}
