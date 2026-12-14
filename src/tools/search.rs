//! Global project search.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

use crate::client::Query;
use crate::mcp::TaigaServer;
use crate::mcp::params::SearchParams;
use crate::mcp::response;

#[tool_router(router = search_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_search",
        description = "Search across user stories, tasks, issues and wiki pages of a project. `project` is the numeric project id and the search term goes in `text`.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn search(&self, Parameters(params): Parameters<SearchParams>) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", params.project)
            .insert("text", &params.text);
        response::finish(self.client().get("/search", &query).await)
    }
}
