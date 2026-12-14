//! User tools.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

use crate::client::Query;
use crate::mcp::params::{IdParams, UserListParams};
use crate::mcp::{TaigaServer, response};
use crate::tools::{fetch_list, with_filters};

#[tool_router(router = users_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_users_list",
        description = "List users, optionally filtered by project.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn users_list(
        &self,
        Parameters(params): Parameters<UserListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert_opt("project", params.project);
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            "/users",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_users_get",
        description = "Get a user by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn users_get(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/users/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_users_me",
        description = "Get the authenticated user profile.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn users_me(&self) -> CallToolResult {
        response::finish(self.client().get("/users/me", &Query::new()).await)
    }

    #[tool(
        name = "taiga_users_stats",
        description = "Get statistics for a user.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn users_stats(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/users/{}/stats", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_users_liked",
        description = "List projects liked by a user.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn users_liked(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/users/{}/liked", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_users_voted",
        description = "List items voted by a user.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn users_voted(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/users/{}/voted", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_users_watched",
        description = "List items watched by a user.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn users_watched(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/users/{}/watched", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_users_contacts",
        description = "List contacts of a user.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn users_contacts(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/users/{}/contacts", params.id), &Query::new())
                .await,
        )
    }
}
