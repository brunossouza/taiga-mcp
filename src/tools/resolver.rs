//! Slug/ref to id resolution.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

use crate::client::Query;
use crate::mcp::params::{
    ResolverProjectParams, ResolverProjectRefParams, ResolverProjectSlugParams,
};
use crate::mcp::{TaigaServer, response};

#[tool_router(router = resolver_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_resolver_project",
        description = "Resolve a project slug to its id.",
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
        response::finish(self.client().get("/resolver", &query).await)
    }

    #[tool(
        name = "taiga_resolver_userstory",
        description = "Resolve a user story reference number to its id.",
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
        response::finish(self.client().get("/resolver", &query).await)
    }

    #[tool(
        name = "taiga_resolver_issue",
        description = "Resolve an issue reference number to its id.",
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
        response::finish(self.client().get("/resolver", &query).await)
    }

    #[tool(
        name = "taiga_resolver_task",
        description = "Resolve a task reference number to its id.",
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
        response::finish(self.client().get("/resolver", &query).await)
    }

    #[tool(
        name = "taiga_resolver_epic",
        description = "Resolve an epic reference number to its id.",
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
        response::finish(self.client().get("/resolver", &query).await)
    }

    #[tool(
        name = "taiga_resolver_milestone",
        description = "Resolve a milestone slug to its id.",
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
        response::finish(self.client().get("/resolver", &query).await)
    }

    #[tool(
        name = "taiga_resolver_wiki",
        description = "Resolve a wiki page slug to its id.",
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
        response::finish(self.client().get("/resolver", &query).await)
    }
}
