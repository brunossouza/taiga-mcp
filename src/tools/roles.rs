//! Role and permission tools.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

use crate::client::Query;
use crate::mcp::params::{IdParams, RoleCreateParams, RoleListParams, RoleUpdateParams};
use crate::mcp::{TaigaServer, response};
use crate::tools::{body, create_body, fetch_list, update_body, with_filters};

#[tool_router(router = roles_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_roles_list",
        description = "List project roles, optionally filtered by project.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn roles_list(
        &self,
        Parameters(params): Parameters<RoleListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert_opt("project", params.project);
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            "/roles",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_roles_create",
        description = "Create a project role with permissions and order.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn roles_create(
        &self,
        Parameters(params): Parameters<RoleCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/roles", &create_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_roles_get",
        description = "Get a role by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn roles_get(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/roles/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_roles_update",
        description = "Partially update a role.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn roles_update(
        &self,
        Parameters(params): Parameters<RoleUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .patch(
                    &format!("/roles/{}", params.id),
                    &update_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_roles_delete",
        description = "Delete a role. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn roles_delete(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_destructive() {
            return response::error(&error);
        }
        response::finish_delete(
            self.client().delete(&format!("/roles/{}", params.id)).await,
            "Role",
        )
    }
}
