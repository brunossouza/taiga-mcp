//! User story tools.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::Value;

use crate::client::Query;
use crate::mcp::params::{
    AttachmentsListParams, IdParams, RefParams, UserStoryBulkCreateParams,
    UserStoryBulkKanbanOrderParams, UserStoryBulkMilestoneParams, UserStoryBulkOrderParams,
    UserStoryBulkSprintOrderParams, UserStoryCreateParams, UserStoryListParams,
    UserStoryUpdateParams, WatchParams,
};
use crate::mcp::{TaigaServer, response};
use crate::tools::{body, create_body, fetch_list, object, opt_value, update_body, with_filters};

#[tool_router(router = userstories_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_userstories_list",
        description = "List user stories of a project with filters and pagination.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn userstories_list(
        &self,
        Parameters(params): Parameters<UserStoryListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", params.project)
            .insert_opt("status", params.status)
            .insert_opt("assigned_to", params.assigned_to)
            .insert_opt("owner", params.owner)
            .insert_opt("epic", params.epic)
            .insert_opt("milestone", params.milestone)
            .insert_opt("role", params.role)
            .insert_opt("watchers", params.watchers)
            .insert_opt("exclude_status", params.exclude_status)
            .insert_opt("exclude_assigned_to", params.exclude_assigned_to)
            .insert_opt("exclude_epic", params.exclude_epic)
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
            "/userstories",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_userstories_create",
        description = "Create a user story in a project.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_create(
        &self,
        Parameters(params): Parameters<UserStoryCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/userstories", &create_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_userstories_get",
        description = "Get a user story by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn userstories_get(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/userstories/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_userstories_get_by_ref",
        description = "Get a user story by project id and reference number. Prefer this over `taiga_resolver_userstory` plus `taiga_userstories_get`.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn userstories_get_by_ref(
        &self,
        Parameters(params): Parameters<RefParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("ref", params.r#ref)
            .insert("project", params.project);
        response::finish(self.client().get("/userstories/by_ref", &query).await)
    }

    #[tool(
        name = "taiga_userstories_update",
        description = "Partially update a user story. `version` must be current.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_update(
        &self,
        Parameters(params): Parameters<UserStoryUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .patch(
                    &format!("/userstories/{}", params.id),
                    &update_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_userstories_delete",
        description = "Delete a user story. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_delete(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_destructive() {
            return response::error(&error);
        }
        response::finish_delete(
            self.client()
                .delete(&format!("/userstories/{}", params.id))
                .await,
            "User story",
        )
    }

    #[tool(
        name = "taiga_userstories_bulk_create",
        description = "Create several user stories from a newline-separated subject list.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_bulk_create(
        &self,
        Parameters(params): Parameters<UserStoryBulkCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/userstories/bulk_create", &create_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_userstories_bulk_update_backlog_order",
        description = "Reorder several user stories in the backlog.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_bulk_update_backlog_order(
        &self,
        Parameters(params): Parameters<UserStoryBulkOrderParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post(
                    "/userstories/bulk_update_backlog_order",
                    &create_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_userstories_bulk_update_sprint_order",
        description = "Reorder several user stories inside a sprint.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_bulk_update_sprint_order(
        &self,
        Parameters(params): Parameters<UserStoryBulkSprintOrderParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post(
                    "/userstories/bulk_update_backlog_order",
                    &create_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_userstories_bulk_update_kanban_order",
        description = "Reorder several user stories on the kanban board.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_bulk_update_kanban_order(
        &self,
        Parameters(params): Parameters<UserStoryBulkKanbanOrderParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post(
                    "/userstories/bulk_update_kanban_order",
                    &create_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_userstories_bulk_update_milestone",
        description = "Move several user stories to a milestone (sprint).",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_bulk_update_milestone(
        &self,
        Parameters(params): Parameters<UserStoryBulkMilestoneParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(
                    "/userstories/bulk_update_milestone",
                    &create_body(body(&params)),
                )
                .await,
            "User stories moved to milestone.",
        )
    }

    #[tool(
        name = "taiga_userstories_filters_data",
        description = "Get the filter options available for user stories of a project.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn userstories_filters_data(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert("project", params.id);
        response::finish(self.client().get("/userstories/filters_data", &query).await)
    }

    #[tool(
        name = "taiga_userstories_upvote",
        description = "Vote a user story.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_upvote(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/userstories/{}/upvote", params.id), &Value::Null)
                .await,
            "User story upvoted.",
        )
    }

    #[tool(
        name = "taiga_userstories_downvote",
        description = "Remove your vote from a user story.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_downvote(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(
                    &format!("/userstories/{}/downvote", params.id),
                    &Value::Null,
                )
                .await,
            "User story vote removed.",
        )
    }

    #[tool(
        name = "taiga_userstories_voters",
        description = "List user story voters.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn userstories_voters(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/userstories/{}/voters", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_userstories_watch",
        description = "Watch a user story. notify_level: 1 = all, 2 = involved, 3 = none.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_watch(
        &self,
        Parameters(params): Parameters<WatchParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![("notify_level", opt_value(&params.notify_level))]);
        response::finish_action(
            self.client()
                .post(&format!("/userstories/{}/watch", params.id), &payload)
                .await,
            "Now watching user story.",
        )
    }

    #[tool(
        name = "taiga_userstories_unwatch",
        description = "Stop watching a user story.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn userstories_unwatch(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/userstories/{}/unwatch", params.id), &Value::Null)
                .await,
            "Stopped watching user story.",
        )
    }

    #[tool(
        name = "taiga_userstories_watchers",
        description = "List user story watchers.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn userstories_watchers(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(
                    &format!("/userstories/{}/watchers", params.id),
                    &Query::new(),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_userstories_attachments_list",
        description = "List attachments of a user story.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn userstories_attachments_list(
        &self,
        Parameters(params): Parameters<AttachmentsListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", params.project)
            .insert("object_id", params.object_id);
        fetch_list(
            self,
            "/userstories/attachments",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_userstories_attachment_get",
        description = "Get a user story attachment by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn userstories_attachment_get(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(
                    &format!("/userstories/attachments/{}", params.id),
                    &Query::new(),
                )
                .await,
        )
    }
}
