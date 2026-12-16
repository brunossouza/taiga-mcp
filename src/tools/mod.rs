//! Tool implementations, grouped by Taiga domain.

pub mod attachments;
pub mod custom_attributes;
pub mod epics;
pub mod export_import;
pub mod history;
pub mod issues;
pub mod memberships;
pub mod milestones;
pub mod projects;
pub mod resolver;
pub mod roles;
pub mod search;
pub mod statuses;
pub mod tasks;
pub mod timeline;
pub mod users;
pub mod userstories;
pub mod webhooks;
pub mod wiki;

use rmcp::model::CallToolResult;
use serde::Serialize;
use serde_json::Value;

use crate::client::Query;
use crate::mcp::params::Filters;
use crate::mcp::{TaigaServer, response};

/// Every tool exposed by the `core` toolset (69, matching the reference server).
pub const CORE_TOOLS: &[&str] = &[
    // projects
    "projects_list",
    "projects_create",
    "projects_get",
    "projects_get_by_slug",
    "projects_update",
    "projects_delete",
    "projects_stats",
    "projects_member_stats",
    "projects_issues_stats",
    "projects_create_tag",
    "projects_edit_tag",
    "projects_delete_tag",
    "projects_like",
    "projects_unlike",
    "projects_fans",
    "projects_watch",
    "projects_unwatch",
    "projects_watchers",
    // user stories
    "userstories_list",
    "userstories_create",
    "userstories_get",
    "userstories_get_by_ref",
    "userstories_update",
    "userstories_delete",
    "userstories_bulk_create",
    "userstories_bulk_update_backlog_order",
    "userstories_bulk_update_sprint_order",
    "userstories_bulk_update_kanban_order",
    "userstories_filters_data",
    "userstories_upvote",
    "userstories_downvote",
    "userstories_voters",
    "userstories_watch",
    "userstories_unwatch",
    "userstories_watchers",
    "userstories_attachments_list",
    "userstories_attachment_get",
    // tasks
    "tasks_list",
    "tasks_create",
    "tasks_get",
    "tasks_get_by_ref",
    "tasks_update",
    "tasks_delete",
    "tasks_bulk_create",
    "tasks_filters_data",
    "tasks_upvote",
    "tasks_downvote",
    "tasks_voters",
    "tasks_watch",
    "tasks_unwatch",
    "tasks_watchers",
    "tasks_attachments_list",
    "tasks_attachment_get",
    // issues
    "issues_list",
    "issues_create",
    "issues_get",
    "issues_get_by_ref",
    "issues_update",
    "issues_delete",
    "issues_bulk_create",
    "issues_filters_data",
    "issues_upvote",
    "issues_downvote",
    "issues_voters",
    "issues_watch",
    "issues_unwatch",
    "issues_watchers",
    "issues_attachments_list",
    "issues_attachment_get",
];

/// Tools available on top of the core parity set.
pub const EXTRA_TOOLS: &[&str] = &[
    "userstories_bulk_update_milestone",
    "userstories_attachment_create",
    "userstories_attachment_update",
    "userstories_attachment_delete",
    "tasks_attachment_create",
    "tasks_attachment_update",
    "tasks_attachment_delete",
    "issues_attachment_create",
    "issues_attachment_update",
    "issues_attachment_delete",
    // epics
    "epics_list",
    "epics_create",
    "epics_get",
    "epics_get_by_ref",
    "epics_update",
    "epics_delete",
    "epics_bulk_create",
    "epics_filters_data",
    "epics_related_userstories_list",
    "epics_related_userstories_add",
    "epics_related_userstories_remove",
    "epics_related_userstories_bulk_create",
    "epics_upvote",
    "epics_downvote",
    "epics_voters",
    "epics_watch",
    "epics_unwatch",
    "epics_watchers",
    "epics_attachments_list",
    "epics_attachment_get",
    "epics_attachment_create",
    "epics_attachment_update",
    "epics_attachment_delete",
    // milestones
    "milestones_list",
    "milestones_create",
    "milestones_get",
    "milestones_update",
    "milestones_delete",
    "milestones_stats",
    "milestones_watch",
    "milestones_unwatch",
    "milestones_watchers",
    // wiki
    "wiki_list",
    "wiki_create",
    "wiki_get",
    "wiki_get_by_slug",
    "wiki_update",
    "wiki_delete",
    "wiki_watch",
    "wiki_unwatch",
    "wiki_watchers",
    "wiki_attachments_list",
    "wiki_attachment_create",
    "wiki_attachment_update",
    "wiki_attachment_delete",
    "wiki_links_list",
    "wiki_links_create",
    "wiki_links_get",
    "wiki_links_update",
    "wiki_links_delete",
    // memberships
    "memberships_list",
    "memberships_create",
    "memberships_get",
    "memberships_update",
    "memberships_delete",
    "memberships_bulk_create",
    // roles
    "roles_list",
    "roles_create",
    "roles_get",
    "roles_update",
    "roles_delete",
    // users
    "users_list",
    "users_get",
    "users_me",
    "users_stats",
    "users_liked",
    "users_voted",
    "users_watched",
    "users_contacts",
    // taxonomies
    "statuses_list",
    "statuses_create",
    "statuses_get",
    "statuses_update",
    "statuses_delete",
    "statuses_bulk_update_order",
    // custom attributes
    "custom_attributes_list",
    "custom_attributes_create",
    "custom_attributes_get",
    "custom_attributes_update",
    "custom_attributes_delete",
    "custom_attributes_values_get",
    "custom_attributes_values_update",
    // resolver
    "resolver_project",
    "resolver_userstory",
    "resolver_issue",
    "resolver_task",
    "resolver_epic",
    "resolver_milestone",
    "resolver_wiki",
    // search and timeline
    "search",
    "timeline_user",
    "timeline_profile",
    "timeline_project",
    // history
    "history_get",
    "history_comment_create",
    "history_comment_versions",
    "history_comment_edit",
    "history_comment_delete",
    "history_comment_undelete",
    // webhooks
    "webhooks_list",
    "webhooks_create",
    "webhooks_get",
    "webhooks_update",
    "webhooks_delete",
    "webhooks_test",
    "webhooklogs_list",
    "webhooklogs_get",
    "webhooklogs_resend",
    // export/import
    "project_export",
    "project_import",
];

/// Serializes tool parameters into a JSON request body.
pub(crate) fn body<T: Serialize>(value: &T) -> Value {
    serde_json::to_value(value).unwrap_or(Value::Null)
}

/// Serializes an optional field, yielding `Null` when absent.
pub(crate) fn opt_value<T: Serialize>(value: &Option<T>) -> Value {
    value
        .as_ref()
        .and_then(|inner| serde_json::to_value(inner).ok())
        .unwrap_or(Value::Null)
}

/// Builds a JSON object, dropping `Null` entries.
pub(crate) fn object(pairs: Vec<(&str, Value)>) -> Value {
    let mut map = serde_json::Map::new();
    for (key, value) in pairs {
        if !value.is_null() {
            map.insert(key.to_string(), value);
        }
    }
    Value::Object(map)
}

/// Builds a PATCH body: removes `id` (it lives in the URL) and fields that were
/// not provided. Taiga treats PATCH as a partial update and fails when it
/// receives `null` for untouched fields.
pub(crate) fn update_body(mut value: Value) -> Value {
    if let Value::Object(map) = &mut value {
        map.remove("id");
        map.retain(|_, field| !field.is_null());
    }
    value
}

/// Builds a POST body, dropping fields that were not provided. Taiga rejects
/// explicit `null` for several creation fields (for example `watchers` raises
/// a server error and `us_order`/`taskboard_order` fail validation), so
/// optional parameters must be omitted instead of serialized as `null`.
pub(crate) fn create_body(mut value: Value) -> Value {
    if let Value::Object(map) = &mut value {
        map.retain(|_, field| !field.is_null());
    }
    value
}

/// Creates a resource and, when `watchers` is provided, applies it with a
/// follow-up PATCH. Taiga validates `watchers` on POST but its watched-resource
/// serializer ignores the field while creating, so a POST alone never sets
/// watchers (PATCH replaces the watcher list and requires the current version).
pub(crate) async fn create_with_watchers(
    server: &TaigaServer,
    path: &str,
    mut body: Value,
    watchers: Option<Vec<i64>>,
) -> CallToolResult {
    if let Value::Object(map) = &mut body {
        map.remove("watchers");
    }
    let created = match server.client().post(path, &body).await {
        Ok(created) => created,
        Err(error) => return response::error(&error),
    };
    let Some(watchers) = watchers else {
        return response::ok(created.data);
    };
    let id = created.data.get("id").and_then(Value::as_i64);
    let version = created.data.get("version").and_then(Value::as_i64);
    let (Some(id), Some(version)) = (id, version) else {
        return response::error_message(
            "Resource was created, but the response did not include id/version to apply watchers.",
        );
    };
    let payload = object(vec![
        ("version", Value::from(version)),
        ("watchers", serde_json::json!(watchers)),
    ]);
    match server
        .client()
        .patch(&format!("{path}/{id}"), &payload)
        .await
    {
        Ok(updated) => response::ok(updated.data),
        Err(error) => response::error_message(format!(
            "Resource {id} was created, but applying watchers failed: {error}"
        )),
    }
}

pub(crate) fn with_filters(query: Query, filters: &Option<Filters>) -> Query {
    let mut query = query;
    if let Some(filters) = filters {
        query.insert_filters(filters);
    }
    query
}

/// Runs a list call, honoring `all`, `page` and `page_size`.
pub(crate) async fn fetch_list(
    server: &TaigaServer,
    path: &str,
    query: Query,
    page: Option<u32>,
    page_size: Option<u32>,
    all: Option<bool>,
) -> CallToolResult {
    if all.unwrap_or(false) {
        let result = server
            .client()
            .get_all(path, &query, server.config().max_pagination_pages)
            .await;
        return match result {
            Ok(data) => response::ok(data),
            Err(error) => response::error(&error),
        };
    }
    let mut query = query;
    query.insert_opt("page", page);
    query.insert_opt("page_size", page_size);
    response::finish_list(server.client().get(path, &query).await)
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{create_body, update_body};

    #[test]
    fn create_body_drops_only_top_level_nulls() {
        let body = create_body(json!({
            "id": 7,
            "project": 1,
            "subject": "x",
            "watchers": null,
            "is_blocked": false,
            "points": {"1": null, "2": 3.0},
            "tags": []
        }));
        assert_eq!(
            body,
            json!({
                "id": 7,
                "project": 1,
                "subject": "x",
                "is_blocked": false,
                "points": {"1": null, "2": 3.0},
                "tags": []
            })
        );
    }

    #[test]
    fn update_body_drops_id_and_top_level_nulls() {
        let body = update_body(json!({
            "id": 7,
            "version": 2,
            "subject": "x",
            "tags": null,
            "is_blocked": false,
            "points": {"1": 3.0},
            "attributes_values": {"1": null}
        }));
        assert_eq!(
            body,
            json!({
                "version": 2,
                "subject": "x",
                "is_blocked": false,
                "points": {"1": 3.0},
                "attributes_values": {"1": null}
            })
        );
    }
}
