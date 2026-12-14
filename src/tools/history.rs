//! Change history and comment tools.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::Value;

use crate::client::Query;
use crate::mcp::params::{
    HistoryCommentCreateParams, HistoryCommentEditParams, HistoryCommentParams, HistoryParams,
};
use crate::mcp::{TaigaServer, response};
use crate::tools::object;

#[tool_router(router = history_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_history_get",
        description = "Get the change history of a user story, task, issue or wiki page.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn history_get(
        &self,
        Parameters(params): Parameters<HistoryParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(
                    &format!("/history/{}/{}", params.entity.path(), params.id),
                    &Query::new(),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_history_comment_create",
        description = "Add a comment to an entity (posted through a PATCH with the current version).",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn history_comment_create(
        &self,
        Parameters(params): Parameters<HistoryCommentCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![
            ("comment", Value::String(params.comment)),
            ("version", Value::from(params.version)),
        ]);
        response::finish(
            self.client()
                .patch(
                    &format!("{}/{}", params.entity.collection(), params.id),
                    &payload,
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_history_comment_versions",
        description = "List the versions of a history comment.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn history_comment_versions(
        &self,
        Parameters(params): Parameters<HistoryCommentParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert("id", &params.comment_id);
        response::finish(
            self.client()
                .get(
                    &format!(
                        "/history/{}/{}/comment_versions",
                        params.entity.path(),
                        params.id
                    ),
                    &query,
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_history_comment_edit",
        description = "Edit a history comment.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn history_comment_edit(
        &self,
        Parameters(params): Parameters<HistoryCommentEditParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let mut query = Query::new();
        query.insert("id", &params.comment_id);
        let payload = object(vec![("comment", Value::String(params.comment))]);
        response::finish_action(
            self.client()
                .post_query(
                    &format!(
                        "/history/{}/{}/edit_comment",
                        params.entity.path(),
                        params.id
                    ),
                    &query,
                    &payload,
                )
                .await,
            "Comment updated.",
        )
    }

    #[tool(
        name = "taiga_history_comment_delete",
        description = "Delete a history comment (reversible with undelete).",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn history_comment_delete(
        &self,
        Parameters(params): Parameters<HistoryCommentParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let mut query = Query::new();
        query.insert("id", &params.comment_id);
        response::finish_action(
            self.client()
                .post_query(
                    &format!(
                        "/history/{}/{}/delete_comment",
                        params.entity.path(),
                        params.id
                    ),
                    &query,
                    &Value::Null,
                )
                .await,
            "Comment deleted.",
        )
    }

    #[tool(
        name = "taiga_history_comment_undelete",
        description = "Restore a deleted comment.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn history_comment_undelete(
        &self,
        Parameters(params): Parameters<HistoryCommentParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let mut query = Query::new();
        query.insert("id", &params.comment_id);
        response::finish_action(
            self.client()
                .post_query(
                    &format!(
                        "/history/{}/{}/undelete_comment",
                        params.entity.path(),
                        params.id
                    ),
                    &query,
                    &Value::Null,
                )
                .await,
            "Comment restored.",
        )
    }
}
