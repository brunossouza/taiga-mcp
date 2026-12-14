//! Milestone (sprint) tools.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::Value;

use crate::client::Query;
use crate::mcp::params::{
    IdParams, MilestoneCreateParams, MilestoneListParams, MilestoneUpdateParams, WatchParams,
};
use crate::mcp::{TaigaServer, response};
use crate::tools::{body, create_body, fetch_list, object, opt_value, update_body, with_filters};

#[tool_router(router = milestones_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_milestones_list",
        description = "List milestones (sprints) of a project, optionally only open or closed.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn milestones_list(
        &self,
        Parameters(params): Parameters<MilestoneListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert_opt("project", params.project)
            .insert_opt("closed", params.closed)
            .insert_opt("order_by", params.order_by.as_deref());
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            "/milestones",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_milestones_create",
        description = "Create a milestone (sprint) with start and finish dates.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn milestones_create(
        &self,
        Parameters(params): Parameters<MilestoneCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/milestones", &create_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_milestones_get",
        description = "Get a milestone by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn milestones_get(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/milestones/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_milestones_update",
        description = "Partially update a milestone (name, dates, disponibility, closed).",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn milestones_update(
        &self,
        Parameters(params): Parameters<MilestoneUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .patch(
                    &format!("/milestones/{}", params.id),
                    &update_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_milestones_delete",
        description = "Delete a milestone. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn milestones_delete(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_destructive() {
            return response::error(&error);
        }
        response::finish_delete(
            self.client()
                .delete(&format!("/milestones/{}", params.id))
                .await,
            "Milestone",
        )
    }

    #[tool(
        name = "taiga_milestones_stats",
        description = "Get milestone statistics.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn milestones_stats(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/milestones/{}/stats", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_milestones_watch",
        description = "Watch a milestone. notify_level: 1 = all, 2 = involved, 3 = none.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn milestones_watch(
        &self,
        Parameters(params): Parameters<WatchParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![("notify_level", opt_value(&params.notify_level))]);
        response::finish_action(
            self.client()
                .post(&format!("/milestones/{}/watch", params.id), &payload)
                .await,
            "Now watching milestone.",
        )
    }

    #[tool(
        name = "taiga_milestones_unwatch",
        description = "Stop watching a milestone.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn milestones_unwatch(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/milestones/{}/unwatch", params.id), &Value::Null)
                .await,
            "Stopped watching milestone.",
        )
    }

    #[tool(
        name = "taiga_milestones_watchers",
        description = "List milestone watchers.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn milestones_watchers(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(
                    &format!("/milestones/{}/watchers", params.id),
                    &Query::new(),
                )
                .await,
        )
    }
}
