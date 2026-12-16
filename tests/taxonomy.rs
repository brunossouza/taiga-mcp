use std::collections::BTreeMap;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use serde_json::json;
use wiremock::matchers::{body_partial_json, method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

use taiga_mcp::TaigaServer;
use taiga_mcp::config::Config;
use taiga_mcp::mcp::params::{
    CustomAttributeEntity, CustomAttributeValuesUpdateParams, ResolverProjectRefParams,
    SearchParams, TaxonomyBulkOrderParams, TaxonomyCreateParams, TaxonomyDeleteParams,
    TaxonomyListParams, TaxonomyResource, TimelineParams,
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
async fn lists_user_story_statuses() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/userstory-statuses"))
        .and(query_param("project", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 1, "name": "New"}])))
        .mount(&mock)
        .await;

    let result = server
        .statuses_list(Parameters(TaxonomyListParams {
            resource: TaxonomyResource::UserStoryStatus,
            project: Some(1),
            page: None,
            page_size: None,
            all: None,
            filters: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("New"));
}

#[tokio::test]
async fn creates_story_point_with_value() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/points"))
        .and(body_partial_json(json!({"name": "Large", "value": 13.0})))
        .respond_with(ResponseTemplate::new(201).set_body_json(json!({"id": 9})))
        .mount(&mock)
        .await;

    let result = server
        .statuses_create(Parameters(TaxonomyCreateParams {
            resource: TaxonomyResource::Points,
            project: 1,
            name: "Large".to_string(),
            color: None,
            order: Some(4),
            is_closed: None,
            value: Some(13.0),
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn bulk_reorders_with_resource_specific_field() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/task-statuses/bulk_update_order"))
        .and(body_partial_json(json!({
            "project": 1,
            "bulk_task_statuses": [[1, 10], [2, 5]]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 1}])))
        .mount(&mock)
        .await;

    let result = server
        .statuses_bulk_update_order(Parameters(TaxonomyBulkOrderParams {
            resource: TaxonomyResource::TaskStatus,
            project: 1,
            bulk_orders: vec![[1, 10], [2, 5]],
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn updates_epic_custom_attribute_values() {
    let (mock, server) = fixture().await;
    Mock::given(method("PATCH"))
        .and(path("/api/v1/epics/custom-attributes-values/5"))
        .and(body_partial_json(json!({
            "version": 2,
            "attributes_values": {"14": "240 min"}
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"id": 5, "version": 3})))
        .mount(&mock)
        .await;

    let result = server
        .custom_attributes_values_update(Parameters(CustomAttributeValuesUpdateParams {
            entity: CustomAttributeEntity::Epic,
            id: 5,
            version: 2,
            attributes_values: BTreeMap::from([("14".to_string(), json!("240 min"))]),
            description: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("version"));
}

#[tokio::test]
async fn resolves_user_story_ref() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/resolver"))
        .and(query_param("project", "demo"))
        .and(query_param("us", "3"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"us": 42})))
        .mount(&mock)
        .await;

    let result = server
        .resolver_userstory(Parameters(ResolverProjectRefParams {
            project: "demo".to_string(),
            r#ref: 3,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("42"));
}

#[tokio::test]
async fn resolver_404_explains_entity_mismatch() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/resolver"))
        .and(query_param("project", "demo"))
        .and(query_param("us", "3215"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({"_error_message": ""})))
        .mount(&mock)
        .await;

    let result = server
        .resolver_userstory(Parameters(ResolverProjectRefParams {
            project: "demo".to_string(),
            r#ref: 3215,
        }))
        .await;
    assert_eq!(result.is_error, Some(true));
    let message = text(&result);
    assert!(message.contains("user story"), "{message}");
    assert!(message.contains("resolver_task"), "{message}");
    assert!(message.contains("tasks_get_by_ref"), "{message}");
}

#[tokio::test]
async fn searches_project() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/search"))
        .and(query_param("project", "1"))
        .and(query_param("text", "login"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"userstories": [{"id": 1}]})))
        .mount(&mock)
        .await;

    let result = server
        .search(Parameters(SearchParams {
            project: 1,
            text: "login".to_string(),
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn reads_project_timeline() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/timeline/project/1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": "evt"}])))
        .mount(&mock)
        .await;

    let result = server
        .timeline_project(Parameters(TimelineParams {
            id: 1,
            page: None,
            page_size: None,
            all: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}

#[tokio::test]
async fn taxonomy_delete_requires_destructive_opt_in() {
    let (_mock, server) = fixture().await;
    let result = server
        .statuses_delete(Parameters(TaxonomyDeleteParams {
            resource: TaxonomyResource::Priority,
            id: 2,
            move_to: Some(1),
        }))
        .await;
    assert_eq!(result.is_error, Some(true));
    assert!(text(&result).contains("TAIGA_ENABLE_DESTRUCTIVE"));
}

#[tokio::test]
async fn taxonomy_delete_sends_move_to_query() {
    let mock = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/auth"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "auth_token": "token",
            "refresh": "refresh"
        })))
        .mount(&mock)
        .await;
    let map = BTreeMap::from([
        ("TAIGA_URL".to_string(), mock.uri()),
        ("TAIGA_USERNAME".to_string(), "user".to_string()),
        ("TAIGA_PASSWORD".to_string(), "secret".to_string()),
        ("TAIGA_ENABLE_DESTRUCTIVE".to_string(), "true".to_string()),
    ]);
    let server = TaigaServer::new(Config::from_map(&map).expect("valid config")).expect("server");

    Mock::given(method("DELETE"))
        .and(path("/api/v1/priorities/2"))
        .and(query_param("moveTo", "1"))
        .respond_with(ResponseTemplate::new(204))
        .mount(&mock)
        .await;

    let result = server
        .statuses_delete(Parameters(TaxonomyDeleteParams {
            resource: TaxonomyResource::Priority,
            id: 2,
            move_to: Some(1),
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("deleted"));
}

#[tokio::test]
async fn lists_epic_statuses() {
    let (mock, server) = fixture().await;
    Mock::given(method("GET"))
        .and(path("/api/v1/epic-statuses"))
        .and(query_param("project", "1"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 7, "name": "Open"}])))
        .mount(&mock)
        .await;

    let result = server
        .statuses_list(Parameters(TaxonomyListParams {
            resource: TaxonomyResource::EpicStatus,
            project: Some(1),
            page: None,
            page_size: None,
            all: None,
            filters: None,
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
    assert!(text(&result).contains("Open"));
}

#[tokio::test]
async fn bulk_reorders_epic_statuses() {
    let (mock, server) = fixture().await;
    Mock::given(method("POST"))
        .and(path("/api/v1/epic-statuses/bulk_update_order"))
        .and(body_partial_json(json!({
            "project": 1,
            "bulk_epic_statuses": [[1, 10], [2, 5]]
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!([{"id": 1}])))
        .mount(&mock)
        .await;

    let result = server
        .statuses_bulk_update_order(Parameters(TaxonomyBulkOrderParams {
            resource: TaxonomyResource::EpicStatus,
            project: 1,
            bulk_orders: vec![[1, 10], [2, 5]],
        }))
        .await;
    assert_ne!(result.is_error, Some(true), "{}", text(&result));
}
