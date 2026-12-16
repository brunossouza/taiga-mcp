use std::collections::BTreeMap;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use serde_json::json;
use wiremock::matchers::{body_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use taiga_mcp::TaigaServer;
use taiga_mcp::config::Config;
use taiga_mcp::mcp::params::{
    EpicCreateParams, EpicListParams, EpicRelateParams, EpicUnrelateParams, EpicUpdateParams,
    MilestoneCreateParams, MilestoneListParams,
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

fn epic_create() -> EpicCreateParams {
    EpicCreateParams {
        project: 1,
        subject: "Checkout revamp".to_string(),
        description: Some("epic description".to_string()),
        status: None,
        assigned_to: None,
        color: Some("#ABCABC".to_string()),
        tags: Some(vec!["ux".to_string()]),
        is_blocked: None,
        blocked_note: None,
        is_closed: None,
        client_requirement: None,
        team_requirement: None,
        epics_order: None,
        watchers: None,
    }
}

#[tokio::test]
async fn creates_epic() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/epics"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 15, "ref": 1})))
        .mount(&mock)
        .await;

    let result = server.epics_create(Parameters(epic_create())).await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("15"));
}

#[tokio::test]
async fn lists_epics_by_project_slug() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/epics"))
        .and(query_param("project__slug", "demo"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 1}])))
        .mount(&mock)
        .await;

    let result = server
        .epics_list(Parameters(EpicListParams {
            project_slug: Some("demo".to_string()),
            ..EpicListParams::default()
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn update_reports_version_conflict() {
    let (mock, server) = fixture().await;
    Mock::given(method("PATCH"))
        .and(path("/api/v1/epics/15"))
        .respond_with(ResponseTemplate::new(409).set_body_json(json!({"version": ["invalid"]})))
        .mount(&mock)
        .await;

    let result = server
        .epics_update(Parameters(EpicUpdateParams {
            id: 15,
            version: 1,
            subject: Some("new".to_string()),
            description: None,
            status: None,
            assigned_to: None,
            color: None,
            tags: None,
            is_blocked: None,
            blocked_note: None,
            is_closed: None,
            client_requirement: None,
            team_requirement: None,
            epics_order: None,
        }))
        .await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("version conflict"));
}

#[tokio::test]
async fn relates_user_story_to_epic() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/epics/15/related_userstories"))
        .and(body_json(json!({"epic": 15, "user_story": 2})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 3, "user_story": 2})))
        .mount(&mock)
        .await;

    let result = server
        .epics_related_userstories_add(Parameters(EpicRelateParams {
            epic_id: 15,
            user_story: 2,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn unrelates_user_story_without_destructive_flag() {
    let (mock, server) = fixture().await;
    Mock::given(method("DELETE"))
        .and(path("/api/v1/epics/15/related_userstories/2"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock)
        .await;

    let result = server
        .epics_related_userstories_remove(Parameters(EpicUnrelateParams {
            epic_id: 15,
            userstory_id: 2,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("removed from epic"));
}

#[tokio::test]
async fn creates_milestone() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/milestones"))
        .respond_with(
            ResponseTemplate::new(201).set_body_json(json!({"id": 4, "name": "Sprint 1"})),
        )
        .mount(&mock)
        .await;

    let result = server
        .milestones_create(Parameters(MilestoneCreateParams {
            project: 1,
            name: "Sprint 1".to_string(),
            estimated_start: "2026-12-01".to_string(),
            estimated_finish: "2026-12-15".to_string(),
            disponibility: Some(30.0),
            slug: None,
            order: None,
            watchers: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("Sprint 1"));
}

#[tokio::test]
async fn filters_open_milestones() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/milestones"))
        .and(query_param("project", "1"))
        .and(query_param("closed", "false"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 4}])))
        .mount(&mock)
        .await;

    let result = server
        .milestones_list(Parameters(MilestoneListParams {
            project: Some(1),
            closed: Some(false),
            ..MilestoneListParams::default()
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn delete_epic_requires_destructive_opt_in() {
    let (_mock, server) = fixture().await;
    let result = server
        .epics_delete(Parameters(taiga_mcp::mcp::params::IdParams { id: 15 }))
        .await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("TAIGA_ENABLE_DESTRUCTIVE"));
}

#[tokio::test]
async fn epic_create_applies_watchers_with_patch() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/epics"))
        .and(body_json(json!({
            "project": 1,
            "subject": "Com watchers",
            "description": "epic description",
            "color": "#ABCABC",
            "tags": ["ux"]
        })))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 15, "version": 1})))
        .mount(&mock)
        .await;
    Mock::given(method("PATCH"))
        .and(path("/api/v1/epics/15"))
        .and(body_json(json!({"version": 1, "watchers": [14]})))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(json!({"id": 15, "version": 2, "watchers": [14]})),
        )
        .mount(&mock)
        .await;

    let mut params = epic_create();
    params.subject = "Com watchers".to_string();
    params.watchers = Some(vec![14]);
    let result = server.epics_create(Parameters(params)).await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(
        text(&result).contains("\"watchers\": [\n    14\n  ]")
            || text(&result).contains("[\n    14\n  ]")
    );
}
