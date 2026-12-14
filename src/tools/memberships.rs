//! Membership (project invitation) tools.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

use crate::client::Query;
use crate::mcp::params::{
    IdParams, MembershipBulkCreateParams, MembershipCreateParams, MembershipListParams,
    MembershipUpdateParams,
};
use crate::mcp::{TaigaServer, response};
use crate::tools::{body, create_body, fetch_list, update_body, with_filters};

#[tool_router(router = memberships_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_memberships_list",
        description = "List project memberships, optionally filtered by project or role.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn memberships_list(
        &self,
        Parameters(params): Parameters<MembershipListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert_opt("project", params.project)
            .insert_opt("role", params.role);
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            "/memberships",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_memberships_create",
        description = "Invite a user (username or email) to a project with a role.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn memberships_create(
        &self,
        Parameters(params): Parameters<MembershipCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/memberships", &create_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_memberships_get",
        description = "Get a membership by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn memberships_get(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/memberships/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_memberships_update",
        description = "Change the role of a member.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn memberships_update(
        &self,
        Parameters(params): Parameters<MembershipUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .patch(
                    &format!("/memberships/{}", params.id),
                    &update_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_memberships_delete",
        description = "Remove a member from a project (reversible by inviting again).",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn memberships_delete(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_delete(
            self.client()
                .delete(&format!("/memberships/{}", params.id))
                .await,
            "Membership",
        )
    }

    #[tool(
        name = "taiga_memberships_bulk_create",
        description = "Invite several users to a project at once.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn memberships_bulk_create(
        &self,
        Parameters(params): Parameters<MembershipBulkCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/memberships/bulk_create", &create_body(body(&params)))
                .await,
        )
    }
}
