//! Task tools.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::Value;

use crate::client::Query;
use crate::mcp::params::{
    AttachmentsListParams, IdParams, RefParams, TaskBulkCreateParams, TaskCreateParams,
    TaskListParams, TaskUpdateParams, WatchParams,
};
use crate::mcp::{TaigaServer, response};
use crate::tools::{body, create_body, fetch_list, object, opt_value, update_body, with_filters};

#[tool_router(router = tasks_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_tasks_list",
        description = "List tasks of a project with filters and pagination.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn tasks_list(
        &self,
        Parameters(params): Parameters<TaskListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", params.project)
            .insert_opt("status", params.status)
            .insert_opt("user_story", params.user_story)
            .insert_opt("assigned_to", params.assigned_to)
            .insert_opt("owner", params.owner)
            .insert_opt("milestone", params.milestone)
            .insert_opt("role", params.role)
            .insert_opt("watchers", params.watchers)
            .insert_opt("exclude_status", params.exclude_status)
            .insert_opt("exclude_assigned_to", params.exclude_assigned_to)
            .insert_opt("exclude_owner", params.exclude_owner)
            .insert_opt("order_by", params.order_by.as_deref());
        if let Some(tags) = &params.tags {
            query.insert_list("tags", tags);
        }
        if let Some(tags) = &params.exclude_tags {
            query.insert_list("exclude_tags", tags);
        }
        if let Some(is_closed) = params.is_closed {
            query.insert("status__is_closed", is_closed);
        }
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            "/tasks",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_tasks_create",
        description = "Create a task in a project.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn tasks_create(
        &self,
        Parameters(params): Parameters<TaskCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/tasks", &create_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_tasks_get",
        description = "Get a task by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn tasks_get(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/tasks/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_tasks_get_by_ref",
        description = "Get a task by project id and reference number. Prefer this over `taiga_resolver_task` plus `taiga_tasks_get`.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn tasks_get_by_ref(
        &self,
        Parameters(params): Parameters<RefParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("ref", params.r#ref)
            .insert("project", params.project);
        response::finish(self.client().get("/tasks/by_ref", &query).await)
    }

    #[tool(
        name = "taiga_tasks_update",
        description = "Partially update a task. `version` must be current.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn tasks_update(
        &self,
        Parameters(params): Parameters<TaskUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .patch(
                    &format!("/tasks/{}", params.id),
                    &update_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_tasks_delete",
        description = "Delete a task. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn tasks_delete(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_destructive() {
            return response::error(&error);
        }
        response::finish_delete(
            self.client().delete(&format!("/tasks/{}", params.id)).await,
            "Task",
        )
    }

    #[tool(
        name = "taiga_tasks_bulk_create",
        description = "Create several tasks from a newline-separated subject list. Taiga requires `milestone_id`; `user_story_id` is sent as `us_id`.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn tasks_bulk_create(
        &self,
        Parameters(params): Parameters<TaskBulkCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![
            ("project_id", Value::from(params.project_id)),
            ("status_id", opt_value(&params.status_id)),
            ("milestone_id", opt_value(&params.milestone_id)),
            ("us_id", opt_value(&params.user_story_id)),
            ("bulk_tasks", Value::String(params.bulk_tasks)),
        ]);
        response::finish(self.client().post("/tasks/bulk_create", &payload).await)
    }

    #[tool(
        name = "taiga_tasks_filters_data",
        description = "Get the filter options available for tasks of a project.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn tasks_filters_data(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert("project", params.id);
        response::finish(self.client().get("/tasks/filters_data", &query).await)
    }

    #[tool(
        name = "taiga_tasks_upvote",
        description = "Vote a task.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn tasks_upvote(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/tasks/{}/upvote", params.id), &Value::Null)
                .await,
            "Task upvoted.",
        )
    }

    #[tool(
        name = "taiga_tasks_downvote",
        description = "Remove your vote from a task.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn tasks_downvote(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/tasks/{}/downvote", params.id), &Value::Null)
                .await,
            "Task vote removed.",
        )
    }

    #[tool(
        name = "taiga_tasks_voters",
        description = "List task voters.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn tasks_voters(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/tasks/{}/voters", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_tasks_watch",
        description = "Watch a task. notify_level: 1 = all, 2 = involved, 3 = none.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn tasks_watch(&self, Parameters(params): Parameters<WatchParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![("notify_level", opt_value(&params.notify_level))]);
        response::finish_action(
            self.client()
                .post(&format!("/tasks/{}/watch", params.id), &payload)
                .await,
            "Now watching task.",
        )
    }

    #[tool(
        name = "taiga_tasks_unwatch",
        description = "Stop watching a task.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn tasks_unwatch(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/tasks/{}/unwatch", params.id), &Value::Null)
                .await,
            "Stopped watching task.",
        )
    }

    #[tool(
        name = "taiga_tasks_watchers",
        description = "List task watchers.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn tasks_watchers(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/tasks/{}/watchers", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_tasks_attachments_list",
        description = "List attachments of a task.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn tasks_attachments_list(
        &self,
        Parameters(params): Parameters<AttachmentsListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", params.project)
            .insert("object_id", params.object_id);
        fetch_list(
            self,
            "/tasks/attachments",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_tasks_attachment_get",
        description = "Get a task attachment by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn tasks_attachment_get(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/tasks/attachments/{}", params.id), &Query::new())
                .await,
        )
    }
}
