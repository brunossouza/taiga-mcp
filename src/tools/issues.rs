//! Issue tools.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::Value;

use crate::client::Query;
use crate::mcp::params::{
    AttachmentsListParams, IdParams, IssueBulkCreateParams, IssueCreateParams, IssueListParams,
    IssueUpdateParams, RefParams, WatchParams,
};
use crate::mcp::{TaigaServer, response};
use crate::tools::{body, create_body, fetch_list, object, opt_value, update_body, with_filters};

#[tool_router(router = issues_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_issues_list",
        description = "List issues of a project with filters and pagination.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn issues_list(
        &self,
        Parameters(params): Parameters<IssueListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", params.project)
            .insert_opt("status", params.status)
            .insert_opt("severity", params.severity)
            .insert_opt("priority", params.priority)
            .insert_opt("type", params.issue_type)
            .insert_opt("assigned_to", params.assigned_to)
            .insert_opt("owner", params.owner)
            .insert_opt("milestone", params.milestone)
            .insert_opt("role", params.role)
            .insert_opt("watchers", params.watchers)
            .insert_opt("exclude_status", params.exclude_status)
            .insert_opt("exclude_severity", params.exclude_severity)
            .insert_opt("exclude_priority", params.exclude_priority)
            .insert_opt("exclude_assigned_to", params.exclude_assigned_to)
            .insert_opt("order_by", params.order_by.as_deref());
        if let Some(tags) = &params.tags {
            query.insert_list("tags", tags);
        }
        if let Some(is_closed) = params.is_closed {
            query.insert("status__is_closed", is_closed);
        }
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            "/issues",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_issues_create",
        description = "Create an issue in a project.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn issues_create(
        &self,
        Parameters(params): Parameters<IssueCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/issues", &create_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_issues_get",
        description = "Get an issue by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn issues_get(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/issues/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_issues_get_by_ref",
        description = "Get an issue by project id and reference number. Prefer this over `taiga_resolver_issue` plus `taiga_issues_get`.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn issues_get_by_ref(
        &self,
        Parameters(params): Parameters<RefParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("ref", params.r#ref)
            .insert("project", params.project);
        response::finish(self.client().get("/issues/by_ref", &query).await)
    }

    #[tool(
        name = "taiga_issues_update",
        description = "Partially update an issue. `version` must be current.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn issues_update(
        &self,
        Parameters(params): Parameters<IssueUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .patch(
                    &format!("/issues/{}", params.id),
                    &update_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_issues_delete",
        description = "Delete an issue. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn issues_delete(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_destructive() {
            return response::error(&error);
        }
        response::finish_delete(
            self.client()
                .delete(&format!("/issues/{}", params.id))
                .await,
            "Issue",
        )
    }

    #[tool(
        name = "taiga_issues_bulk_create",
        description = "Create several issues from a newline-separated subject list.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn issues_bulk_create(
        &self,
        Parameters(params): Parameters<IssueBulkCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/issues/bulk_create", &create_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_issues_filters_data",
        description = "Get the filter options available for issues of a project.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn issues_filters_data(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert("project", params.id);
        response::finish(self.client().get("/issues/filters_data", &query).await)
    }

    #[tool(
        name = "taiga_issues_upvote",
        description = "Vote an issue.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn issues_upvote(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/issues/{}/upvote", params.id), &Value::Null)
                .await,
            "Issue upvoted.",
        )
    }

    #[tool(
        name = "taiga_issues_downvote",
        description = "Remove your vote from an issue.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn issues_downvote(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/issues/{}/downvote", params.id), &Value::Null)
                .await,
            "Issue vote removed.",
        )
    }

    #[tool(
        name = "taiga_issues_voters",
        description = "List issue voters.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn issues_voters(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/issues/{}/voters", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_issues_watch",
        description = "Watch an issue. notify_level: 1 = all, 2 = involved, 3 = none.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn issues_watch(
        &self,
        Parameters(params): Parameters<WatchParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![("notify_level", opt_value(&params.notify_level))]);
        response::finish_action(
            self.client()
                .post(&format!("/issues/{}/watch", params.id), &payload)
                .await,
            "Now watching issue.",
        )
    }

    #[tool(
        name = "taiga_issues_unwatch",
        description = "Stop watching an issue.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn issues_unwatch(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/issues/{}/unwatch", params.id), &Value::Null)
                .await,
            "Stopped watching issue.",
        )
    }

    #[tool(
        name = "taiga_issues_watchers",
        description = "List issue watchers.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn issues_watchers(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/issues/{}/watchers", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_issues_attachments_list",
        description = "List attachments of an issue.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn issues_attachments_list(
        &self,
        Parameters(params): Parameters<AttachmentsListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", params.project)
            .insert("object_id", params.object_id);
        fetch_list(
            self,
            "/issues/attachments",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_issues_attachment_get",
        description = "Get an issue attachment by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn issues_attachment_get(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/issues/attachments/{}", params.id), &Query::new())
                .await,
        )
    }
}
