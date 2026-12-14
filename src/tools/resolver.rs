//! Slug/ref to id resolution.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

use crate::client::{ApiResponse, Query};
use crate::error::TaigaError;
use crate::mcp::params::{
    ResolverProjectParams, ResolverProjectRefParams, ResolverProjectSlugParams,
};
use crate::mcp::{TaigaServer, response};

/// Renders resolver responses, adding actionable context to empty 404 errors.
fn finish_resolver(
    result: Result<ApiResponse, TaigaError>,
    not_found_hint: &str,
) -> CallToolResult {
    match result {
        Err(TaigaError::Api {
            status: 404,
            method,
            path,
            body,
        }) => response::error_message(format!(
            "Taiga API error 404 ({method} {path}): {not_found_hint} Taiga response: {body}"
        )),
        other => response::finish(other),
    }
}

#[tool_router(router = resolver_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_resolver_project",
        description = "Resolve a project slug to its numeric id. `project` must be the slug, not the numeric id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn resolver_project(
        &self,
        Parameters(params): Parameters<ResolverProjectParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert("project", &params.project);
        finish_resolver(
            self.client().get("/resolver", &query).await,
            "Project slug not found. Check the slug returned by `taiga_projects_list`.",
        )
    }

    #[tool(
        name = "taiga_resolver_userstory",
        description = "Resolve a user story reference (`ref`) to its id using the project slug. Returns Taiga's resolver object where the user story id is the `us` field. Prefer `taiga_userstories_get_by_ref` when you need the story itself. Task references use `taiga_resolver_task` or `taiga_tasks_get_by_ref`.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn resolver_userstory(
        &self,
        Parameters(params): Parameters<ResolverProjectRefParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", &params.project)
            .insert("us", params.r#ref);
        finish_resolver(
            self.client().get("/resolver", &query).await,
            "User story not found. Check the project slug and that `ref` is a user story reference; task references use `taiga_resolver_task` or `taiga_tasks_get_by_ref`.",
        )
    }

    #[tool(
        name = "taiga_resolver_issue",
        description = "Resolve an issue reference (`ref`) to its id using the project slug. Returns Taiga's resolver object where the issue id is the `issue` field. Prefer `taiga_issues_get_by_ref` when you need the issue itself.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn resolver_issue(
        &self,
        Parameters(params): Parameters<ResolverProjectRefParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", &params.project)
            .insert("issue", params.r#ref);
        finish_resolver(
            self.client().get("/resolver", &query).await,
            "Issue not found. Check the project slug and that `ref` is an issue reference.",
        )
    }

    #[tool(
        name = "taiga_resolver_task",
        description = "Resolve a task reference (`ref`) to its id using the project slug. Returns Taiga's resolver object where the task id is the `task` field. Prefer `taiga_tasks_get_by_ref` when you need the task itself. User story references use `taiga_resolver_userstory` or `taiga_userstories_get_by_ref`.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn resolver_task(
        &self,
        Parameters(params): Parameters<ResolverProjectRefParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", &params.project)
            .insert("task", params.r#ref);
        finish_resolver(
            self.client().get("/resolver", &query).await,
            "Task not found. Check the project slug and that `ref` is a task reference; user story references use `taiga_resolver_userstory` or `taiga_userstories_get_by_ref`.",
        )
    }

    #[tool(
        name = "taiga_resolver_epic",
        description = "Resolve an epic reference (`ref`) to its id using the project slug. Returns Taiga's resolver object where the epic id is the `epic` field. Prefer `taiga_epics_get_by_ref` when you need the epic itself.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn resolver_epic(
        &self,
        Parameters(params): Parameters<ResolverProjectRefParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", &params.project)
            .insert("epic", params.r#ref);
        finish_resolver(
            self.client().get("/resolver", &query).await,
            "Epic not found. Check the project slug and that `ref` is an epic reference.",
        )
    }

    #[tool(
        name = "taiga_resolver_milestone",
        description = "Resolve a milestone slug to its id using the project slug. Returns Taiga's resolver object containing the resolved milestone id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn resolver_milestone(
        &self,
        Parameters(params): Parameters<ResolverProjectSlugParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", &params.project)
            .insert("milestone", &params.slug);
        finish_resolver(
            self.client().get("/resolver", &query).await,
            "Milestone not found. Check the project slug and milestone slug.",
        )
    }

    #[tool(
        name = "taiga_resolver_wiki",
        description = "Resolve a wiki page slug to its id using the project slug. Returns Taiga's resolver object containing the resolved wiki page id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn resolver_wiki(
        &self,
        Parameters(params): Parameters<ResolverProjectSlugParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", &params.project)
            .insert("wiki", &params.slug);
        finish_resolver(
            self.client().get("/resolver", &query).await,
            "Wiki page not found. Check the project slug and wiki page slug.",
        )
    }
}
