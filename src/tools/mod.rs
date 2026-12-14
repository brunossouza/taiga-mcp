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
    "taiga_projects_list",
    "taiga_projects_create",
    "taiga_projects_get",
    "taiga_projects_get_by_slug",
    "taiga_projects_update",
    "taiga_projects_delete",
    "taiga_projects_stats",
    "taiga_projects_member_stats",
    "taiga_projects_issues_stats",
    "taiga_projects_create_tag",
    "taiga_projects_edit_tag",
    "taiga_projects_delete_tag",
    "taiga_projects_like",
    "taiga_projects_unlike",
    "taiga_projects_fans",
    "taiga_projects_watch",
    "taiga_projects_unwatch",
    "taiga_projects_watchers",
    // user stories
    "taiga_userstories_list",
    "taiga_userstories_create",
    "taiga_userstories_get",
    "taiga_userstories_get_by_ref",
    "taiga_userstories_update",
    "taiga_userstories_delete",
    "taiga_userstories_bulk_create",
    "taiga_userstories_bulk_update_backlog_order",
    "taiga_userstories_bulk_update_sprint_order",
    "taiga_userstories_bulk_update_kanban_order",
    "taiga_userstories_filters_data",
    "taiga_userstories_upvote",
    "taiga_userstories_downvote",
    "taiga_userstories_voters",
    "taiga_userstories_watch",
    "taiga_userstories_unwatch",
    "taiga_userstories_watchers",
    "taiga_userstories_attachments_list",
    "taiga_userstories_attachment_get",
    // tasks
    "taiga_tasks_list",
    "taiga_tasks_create",
    "taiga_tasks_get",
    "taiga_tasks_get_by_ref",
    "taiga_tasks_update",
    "taiga_tasks_delete",
    "taiga_tasks_bulk_create",
    "taiga_tasks_filters_data",
    "taiga_tasks_upvote",
    "taiga_tasks_downvote",
    "taiga_tasks_voters",
    "taiga_tasks_watch",
    "taiga_tasks_unwatch",
    "taiga_tasks_watchers",
    "taiga_tasks_attachments_list",
    "taiga_tasks_attachment_get",
    // issues
    "taiga_issues_list",
    "taiga_issues_create",
    "taiga_issues_get",
    "taiga_issues_get_by_ref",
    "taiga_issues_update",
    "taiga_issues_delete",
    "taiga_issues_bulk_create",
    "taiga_issues_filters_data",
    "taiga_issues_upvote",
    "taiga_issues_downvote",
    "taiga_issues_voters",
    "taiga_issues_watch",
    "taiga_issues_unwatch",
    "taiga_issues_watchers",
    "taiga_issues_attachments_list",
    "taiga_issues_attachment_get",
];

/// Tools available on top of the core parity set.
pub const EXTRA_TOOLS: &[&str] = &[
    "taiga_userstories_bulk_update_milestone",
    "taiga_userstories_attachment_create",
    "taiga_userstories_attachment_update",
    "taiga_userstories_attachment_delete",
    "taiga_tasks_attachment_create",
    "taiga_tasks_attachment_update",
    "taiga_tasks_attachment_delete",
    "taiga_issues_attachment_create",
    "taiga_issues_attachment_update",
    "taiga_issues_attachment_delete",
    // epics
    "taiga_epics_list",
    "taiga_epics_create",
    "taiga_epics_get",
    "taiga_epics_get_by_ref",
    "taiga_epics_update",
    "taiga_epics_delete",
    "taiga_epics_bulk_create",
    "taiga_epics_filters_data",
    "taiga_epics_related_userstories_list",
    "taiga_epics_related_userstories_add",
    "taiga_epics_related_userstories_remove",
    "taiga_epics_related_userstories_bulk_create",
    "taiga_epics_upvote",
    "taiga_epics_downvote",
    "taiga_epics_voters",
    "taiga_epics_watch",
    "taiga_epics_unwatch",
    "taiga_epics_watchers",
    "taiga_epics_attachments_list",
    "taiga_epics_attachment_get",
    "taiga_epics_attachment_create",
    "taiga_epics_attachment_update",
    "taiga_epics_attachment_delete",
    // milestones
    "taiga_milestones_list",
    "taiga_milestones_create",
    "taiga_milestones_get",
    "taiga_milestones_update",
    "taiga_milestones_delete",
    "taiga_milestones_stats",
    "taiga_milestones_watch",
    "taiga_milestones_unwatch",
    "taiga_milestones_watchers",
    // wiki
    "taiga_wiki_list",
    "taiga_wiki_create",
    "taiga_wiki_get",
    "taiga_wiki_get_by_slug",
    "taiga_wiki_update",
    "taiga_wiki_delete",
    "taiga_wiki_watch",
    "taiga_wiki_unwatch",
    "taiga_wiki_watchers",
    "taiga_wiki_attachments_list",
    "taiga_wiki_attachment_create",
    "taiga_wiki_attachment_update",
    "taiga_wiki_attachment_delete",
    "taiga_wiki_links_list",
    "taiga_wiki_links_create",
    "taiga_wiki_links_get",
    "taiga_wiki_links_update",
    "taiga_wiki_links_delete",
    // memberships
    "taiga_memberships_list",
    "taiga_memberships_create",
    "taiga_memberships_get",
    "taiga_memberships_update",
    "taiga_memberships_delete",
    "taiga_memberships_bulk_create",
    // roles
    "taiga_roles_list",
    "taiga_roles_create",
    "taiga_roles_get",
    "taiga_roles_update",
    "taiga_roles_delete",
    // users
    "taiga_users_list",
    "taiga_users_get",
    "taiga_users_me",
    "taiga_users_stats",
    "taiga_users_liked",
    "taiga_users_voted",
    "taiga_users_watched",
    "taiga_users_contacts",
    // taxonomies
    "taiga_statuses_list",
    "taiga_statuses_create",
    "taiga_statuses_get",
    "taiga_statuses_update",
    "taiga_statuses_delete",
    "taiga_statuses_bulk_update_order",
    // custom attributes
    "taiga_custom_attributes_list",
    "taiga_custom_attributes_create",
    "taiga_custom_attributes_get",
    "taiga_custom_attributes_update",
    "taiga_custom_attributes_delete",
    "taiga_custom_attributes_values_get",
    "taiga_custom_attributes_values_update",
    // resolver
    "taiga_resolver_project",
    "taiga_resolver_userstory",
    "taiga_resolver_issue",
    "taiga_resolver_task",
    "taiga_resolver_epic",
    "taiga_resolver_milestone",
    "taiga_resolver_wiki",
    // search and timeline
    "taiga_search",
    "taiga_timeline_user",
    "taiga_timeline_profile",
    "taiga_timeline_project",
    // history
    "taiga_history_get",
    "taiga_history_comment_create",
    "taiga_history_comment_versions",
    "taiga_history_comment_edit",
    "taiga_history_comment_delete",
    "taiga_history_comment_undelete",
    // webhooks
    "taiga_webhooks_list",
    "taiga_webhooks_create",
    "taiga_webhooks_get",
    "taiga_webhooks_update",
    "taiga_webhooks_delete",
    "taiga_webhooks_test",
    "taiga_webhooklogs_list",
    "taiga_webhooklogs_get",
    "taiga_webhooklogs_resend",
    // export/import
    "taiga_project_export",
    "taiga_project_import",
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
