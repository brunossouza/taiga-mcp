//! Project export and import.

use reqwest::multipart::{Form, Part};
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};

use crate::client::Query;
use crate::error::TaigaError;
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
        let bytes = match serde_json::to_vec(&params.dump) {
            Ok(bytes) => bytes,
            Err(error) => {
                return response::error(&TaigaError::Upload(format!(
                    "invalid project dump: {error}"
                )));
            }
        };
        let part = match Part::bytes(bytes)
            .file_name("dump.json")
            .mime_str("application/json")
        {
            Ok(part) => part,
            Err(error) => {
                return response::error(&TaigaError::Upload(format!(
                    "invalid dump upload: {error}"
                )));
            }
        };
        let form = Form::new().part("dump", part);
        response::finish(
            self.client()
                .post_multipart("/importer/load_dump", form)
                .await,
        )
    }
}
