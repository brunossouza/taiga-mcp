//! Project export and import.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

use crate::client::Query;
use crate::mcp::TaigaServer;
use crate::mcp::params::{ExportParams, ImportParams};
use crate::mcp::response;

#[tool_router(router = export_import_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_project_export",
        description = "Export a project. Returns the dump (sync) or an accepted export job (async).",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn project_export(
        &self,
        Parameters(params): Parameters<ExportParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/exporter/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_project_import",
        description = "Import a project from a dump produced by taiga_project_export.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn project_import(
        &self,
        Parameters(params): Parameters<ImportParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/importer/load_dump", &params.dump)
                .await,
        )
    }
}
