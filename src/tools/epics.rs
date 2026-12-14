//! Epic tools.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::Value;

use crate::client::Query;
use crate::mcp::params::{
    AttachmentsListParams, EpicBulkCreateParams, EpicCreateParams, EpicIdParams, EpicListParams,
    EpicRelateParams, EpicRelatedBulkParams, EpicUnrelateParams, EpicUpdateParams, IdParams,
    RefParams, WatchParams,
};
use crate::mcp::{TaigaServer, response};
use crate::tools::{body, create_body, fetch_list, object, opt_value, update_body, with_filters};

#[tool_router(router = epics_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_epics_list",
        description = "List epics by project (id or slug) with filters and pagination.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn epics_list(
        &self,
        Parameters(params): Parameters<EpicListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert_opt("project", params.project)
            .insert_opt("project__slug", params.project_slug.as_deref())
            .insert_opt("assigned_to", params.assigned_to)
            .insert_opt("status", params.status)
            .insert_opt("order_by", params.order_by.as_deref());
        if let Some(is_closed) = params.is_closed {
            query.insert("status__is_closed", is_closed);
        }
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            "/epics",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_epics_create",
        description = "Create an epic in a project.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_create(
        &self,
        Parameters(params): Parameters<EpicCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/epics", &create_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_epics_get",
        description = "Get an epic by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn epics_get(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/epics/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_epics_get_by_ref",
        description = "Get an epic by project id and reference number. Prefer this over `taiga_resolver_epic` plus `taiga_epics_get`.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn epics_get_by_ref(
        &self,
        Parameters(params): Parameters<RefParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("ref", params.r#ref)
            .insert("project", params.project);
        response::finish(self.client().get("/epics/by_ref", &query).await)
    }

    #[tool(
        name = "taiga_epics_update",
        description = "Partially update an epic. `version` must be current.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_update(
        &self,
        Parameters(params): Parameters<EpicUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .patch(
                    &format!("/epics/{}", params.id),
                    &update_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_epics_delete",
        description = "Delete an epic. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_delete(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_destructive() {
            return response::error(&error);
        }
        response::finish_delete(
            self.client().delete(&format!("/epics/{}", params.id)).await,
            "Epic",
        )
    }

    #[tool(
        name = "taiga_epics_bulk_create",
        description = "Create several epics from a newline-separated subject list.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_bulk_create(
        &self,
        Parameters(params): Parameters<EpicBulkCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/epics/bulk_create", &create_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_epics_filters_data",
        description = "Get the filter options available for epics of a project.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn epics_filters_data(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert("project", params.id);
        response::finish(self.client().get("/epics/filters_data", &query).await)
    }

    #[tool(
        name = "taiga_epics_related_userstories_list",
        description = "List the user stories related to an epic.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn epics_related_userstories_list(
        &self,
        Parameters(params): Parameters<EpicIdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(
                    &format!("/epics/{}/related_userstories", params.epic_id),
                    &Query::new(),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_epics_related_userstories_add",
        description = "Relate an existing user story to an epic.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_related_userstories_add(
        &self,
        Parameters(params): Parameters<EpicRelateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![
            ("epic", Value::from(params.epic_id)),
            ("user_story", Value::from(params.user_story)),
        ]);
        response::finish(
            self.client()
                .post(
                    &format!("/epics/{}/related_userstories", params.epic_id),
                    &payload,
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_epics_related_userstories_remove",
        description = "Unlink a user story from an epic (reversible).",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_related_userstories_remove(
        &self,
        Parameters(params): Parameters<EpicUnrelateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .delete(&format!(
                    "/epics/{}/related_userstories/{}",
                    params.epic_id, params.userstory_id
                ))
                .await,
            "User story removed from epic.",
        )
    }

    #[tool(
        name = "taiga_epics_related_userstories_bulk_create",
        description = "Create user stories from a newline-separated list and relate them to an epic.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_related_userstories_bulk_create(
        &self,
        Parameters(params): Parameters<EpicRelatedBulkParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![
            ("project_id", Value::from(params.project_id)),
            ("bulk_userstories", Value::String(params.bulk_userstories)),
        ]);
        response::finish(
            self.client()
                .post(
                    &format!("/epics/{}/related_userstories/bulk_create", params.epic_id),
                    &payload,
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_epics_upvote",
        description = "Vote an epic.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_upvote(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/epics/{}/upvote", params.id), &Value::Null)
                .await,
            "Epic upvoted.",
        )
    }

    #[tool(
        name = "taiga_epics_downvote",
        description = "Remove your vote from an epic.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_downvote(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/epics/{}/downvote", params.id), &Value::Null)
                .await,
            "Epic vote removed.",
        )
    }

    #[tool(
        name = "taiga_epics_voters",
        description = "List epic voters.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn epics_voters(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/epics/{}/voters", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_epics_watch",
        description = "Watch an epic. notify_level: 1 = all, 2 = involved, 3 = none.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_watch(&self, Parameters(params): Parameters<WatchParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![("notify_level", opt_value(&params.notify_level))]);
        response::finish_action(
            self.client()
                .post(&format!("/epics/{}/watch", params.id), &payload)
                .await,
            "Now watching epic.",
        )
    }

    #[tool(
        name = "taiga_epics_unwatch",
        description = "Stop watching an epic.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn epics_unwatch(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/epics/{}/unwatch", params.id), &Value::Null)
                .await,
            "Stopped watching epic.",
        )
    }

    #[tool(
        name = "taiga_epics_watchers",
        description = "List epic watchers.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn epics_watchers(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/epics/{}/watchers", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_epics_attachments_list",
        description = "List attachments of an epic.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn epics_attachments_list(
        &self,
        Parameters(params): Parameters<AttachmentsListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", params.project)
            .insert("object_id", params.object_id);
        fetch_list(
            self,
            "/epics/attachments",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_epics_attachment_get",
        description = "Get an epic attachment by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn epics_attachment_get(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/epics/attachments/{}", params.id), &Query::new())
                .await,
        )
    }
}
