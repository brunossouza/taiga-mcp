use std::collections::BTreeMap;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use serde_json::json;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use taiga_mcp::TaigaServer;
use taiga_mcp::config::Config;
use taiga_mcp::mcp::params::{
    BulkMembershipItem, IdParams, MembershipBulkCreateParams, MembershipCreateParams,
    RoleCreateParams, WikiCreateParams, WikiSlugParams, WikiUpdateParams,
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
async fn creates_wiki_page() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/wiki"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 8, "slug": "home"})))
        .mount(&mock)
        .await;

    let result = server
        .wiki_create(Parameters(WikiCreateParams {
            project: 1,
            slug: "home".to_string(),
            content: "# Home".to_string(),
            watchers: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("home"));
}

#[tokio::test]
async fn gets_wiki_page_by_slug_and_project() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/wiki/by_slug"))
        .and(query_param("slug", "home"))
        .and(query_param("project", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 8})))
        .mount(&mock)
        .await;

    let result = server
        .wiki_get_by_slug(Parameters(WikiSlugParams {
            slug: "home".to_string(),
            project: 1,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn wiki_update_requires_version() {
    let (_mock, server) = fixture().await;
    let result = server
        .wiki_update(Parameters(WikiUpdateParams {
            id: 8,
            version: 3,
            content: Some("new".to_string()),
            slug: None,
        }))
        .await;
    // No mock for /api/v1/wiki/8: it must fail as a tool error, not a panic.
    assert_eq!(result.is_error, Some(true));
}

#[tokio::test]
async fn creates_role_with_permissions() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/roles"))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 3, "name": "QA"})))
        .mount(&mock)
        .await;

    let result = server
        .roles_create(Parameters(RoleCreateParams {
            project: 1,
            name: "QA".to_string(),
            permissions: Some(vec!["view_issues".to_string()]),
            order: Some(30),
            computable: Some(false),
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn invites_member() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/memberships"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 12})))
        .mount(&mock)
        .await;

    let result = server
        .memberships_create(Parameters(MembershipCreateParams {
            project: 1,
            role: 3,
            username: "dev@example.com".to_string(),
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn bulk_invites_members() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/memberships/bulk_create"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 12}, {"id": 13}])))
        .mount(&mock)
        .await;

    let result = server
        .memberships_bulk_create(Parameters(MembershipBulkCreateParams {
            project_id: 1,
            bulk_memberships: vec![
                BulkMembershipItem {
                    role_id: 3,
                    username: "a@example.com".to_string(),
                },
                BulkMembershipItem {
                    role_id: 4,
                    username: "b@example.com".to_string(),
                },
            ],
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn returns_authenticated_user() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/users/me"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(json!({"id": 1, "username": "user"})),
        )
        .mount(&mock)
        .await;

    let result = server.users_me().await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("username"));
}

#[tokio::test]
async fn wiki_delete_requires_destructive_opt_in() {
    let (_mock, server) = fixture().await;
    let result = server.wiki_delete(Parameters(IdParams { id: 8 })).await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("TAIGA_ENABLE_DESTRUCTIVE"));
}
