//! Activity timelines.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

use crate::client::Query;
use crate::mcp::TaigaServer;
use crate::mcp::params::TimelineParams;
use crate::tools::fetch_list;

#[tool_router(router = timeline_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_timeline_user",
        description = "Get the activity timeline of a user.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn timeline_user(
        &self,
        Parameters(params): Parameters<TimelineParams>,
    ) -> CallToolResult {
        let path = format!("/timeline/user/{}", params.id);
        fetch_list(
            self,
            &path,
            Query::new(),
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_timeline_profile",
        description = "Get the public profile timeline of a user.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn timeline_profile(
        &self,
        Parameters(params): Parameters<TimelineParams>,
    ) -> CallToolResult {
        let path = format!("/timeline/profile/{}", params.id);
        fetch_list(
            self,
            &path,
            Query::new(),
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_timeline_project",
        description = "Get the activity timeline of a project.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn timeline_project(
        &self,
        Parameters(params): Parameters<TimelineParams>,
    ) -> CallToolResult {
        let path = format!("/timeline/project/{}", params.id);
        fetch_list(
            self,
            &path,
            Query::new(),
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }
}
