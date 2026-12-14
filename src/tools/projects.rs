//! Project tools.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::Value;

use crate::client::Query;
use crate::mcp::params::{
    IdParams, ProjectCreateParams, ProjectSlugParams, ProjectTagCreateParams,
    ProjectTagDeleteParams, ProjectTagEditParams, ProjectUpdateParams, ProjectsListParams,
    WatchParams,
};
use crate::mcp::{TaigaServer, response};
use crate::tools::{body, create_body, fetch_list, object, opt_value, update_body, with_filters};

#[tool_router(router = projects_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_projects_list",
        description = "List Taiga projects with optional filters and pagination.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn projects_list(
        &self,
        Parameters(params): Parameters<ProjectsListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert_opt("member", params.member)
            .insert_opt("is_looking_for_people", params.is_looking_for_people)
            .insert_opt("is_featured", params.is_featured)
            .insert_opt("is_backlog_activated", params.is_backlog_activated)
            .insert_opt("is_kanban_activated", params.is_kanban_activated)
            .insert_opt("order_by", params.order_by.as_deref());
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            "/projects",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_projects_create",
        description = "Create a Taiga project. Requires at least a name.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn projects_create(
        &self,
        Parameters(params): Parameters<ProjectCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/projects", &create_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_projects_get",
        description = "Get a project by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn projects_get(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/projects/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_projects_get_by_slug",
        description = "Get a project by its slug.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn projects_get_by_slug(
        &self,
        Parameters(params): Parameters<ProjectSlugParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert("slug", &params.slug);
        response::finish(self.client().get("/projects/by_slug", &query).await)
    }

    #[tool(
        name = "taiga_projects_update",
        description = "Partially update a project. `version` must be the current project version.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn projects_update(
        &self,
        Parameters(params): Parameters<ProjectUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .patch(
                    &format!("/projects/{}", params.id),
                    &update_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_projects_delete",
        description = "Delete a project permanently. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn projects_delete(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_destructive() {
            return response::error(&error);
        }
        response::finish_delete(
            self.client()
                .delete(&format!("/projects/{}", params.id))
                .await,
            "Project",
        )
    }

    #[tool(
        name = "taiga_projects_stats",
        description = "Get project statistics.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn projects_stats(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/projects/{}/stats", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_projects_member_stats",
        description = "Get per-member statistics for a project.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn projects_member_stats(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(
                    &format!("/projects/{}/member_stats", params.id),
                    &Query::new(),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_projects_issues_stats",
        description = "Get issue statistics for a project.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn projects_issues_stats(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(
                    &format!("/projects/{}/issues_stats", params.id),
                    &Query::new(),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_projects_create_tag",
        description = "Create a tag in a project.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn projects_create_tag(
        &self,
        Parameters(params): Parameters<ProjectTagCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![
            ("tag", Value::String(params.tag)),
            ("color", opt_value(&params.color)),
        ]);
        response::finish(
            self.client()
                .post(&format!("/projects/{}/create_tag", params.id), &payload)
                .await,
        )
    }

    #[tool(
        name = "taiga_projects_edit_tag",
        description = "Edit a project tag.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn projects_edit_tag(
        &self,
        Parameters(params): Parameters<ProjectTagEditParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![
            ("from_tag", Value::String(params.from_tag)),
            ("to_tag", opt_value(&params.to_tag)),
            ("color", opt_value(&params.color)),
        ]);
        response::finish(
            self.client()
                .post(&format!("/projects/{}/edit_tag", params.id), &payload)
                .await,
        )
    }

    #[tool(
        name = "taiga_projects_delete_tag",
        description = "Delete a project tag.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn projects_delete_tag(
        &self,
        Parameters(params): Parameters<ProjectTagDeleteParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![("tag", Value::String(params.tag))]);
        response::finish(
            self.client()
                .post(&format!("/projects/{}/delete_tag", params.id), &payload)
                .await,
        )
    }

    #[tool(
        name = "taiga_projects_like",
        description = "Like a project.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn projects_like(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/projects/{}/like", params.id), &Value::Null)
                .await,
            "Project liked.",
        )
    }

    #[tool(
        name = "taiga_projects_unlike",
        description = "Remove your like from a project.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn projects_unlike(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/projects/{}/unlike", params.id), &Value::Null)
                .await,
            "Project unliked.",
        )
    }

    #[tool(
        name = "taiga_projects_fans",
        description = "List project fans.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn projects_fans(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/projects/{}/fans", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_projects_watch",
        description = "Watch a project. notify_level: 1 = all, 2 = involved, 3 = none.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn projects_watch(
        &self,
        Parameters(params): Parameters<WatchParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![("notify_level", opt_value(&params.notify_level))]);
        response::finish_action(
            self.client()
                .post(&format!("/projects/{}/watch", params.id), &payload)
                .await,
            "Now watching project.",
        )
    }

    #[tool(
        name = "taiga_projects_unwatch",
        description = "Stop watching a project.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn projects_unwatch(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/projects/{}/unwatch", params.id), &Value::Null)
                .await,
            "Stopped watching project.",
        )
    }

    #[tool(
        name = "taiga_projects_watchers",
        description = "List project watchers.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn projects_watchers(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/projects/{}/watchers", params.id), &Query::new())
                .await,
        )
    }
}
