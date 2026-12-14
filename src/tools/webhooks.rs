//! Webhook and webhook log tools.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::Value;

use crate::client::Query;
use crate::mcp::params::{
    IdParams, WebhookCreateParams, WebhookListParams, WebhookLogListParams, WebhookUpdateParams,
};
use crate::mcp::{TaigaServer, response};
use crate::tools::{body, create_body, fetch_list, update_body, with_filters};

#[tool_router(router = webhooks_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_webhooks_list",
        description = "List webhooks, optionally filtered by project.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn webhooks_list(
        &self,
        Parameters(params): Parameters<WebhookListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert_opt("project", params.project);
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            "/webhooks",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_webhooks_create",
        description = "Create a project webhook.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn webhooks_create(
        &self,
        Parameters(params): Parameters<WebhookCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .post("/webhooks", &create_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_webhooks_get",
        description = "Get a webhook by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn webhooks_get(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/webhooks/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_webhooks_update",
        description = "Partially update a webhook.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn webhooks_update(
        &self,
        Parameters(params): Parameters<WebhookUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .patch(
                    &format!("/webhooks/{}", params.id),
                    &update_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_webhooks_delete",
        description = "Delete a webhook. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn webhooks_delete(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_destructive() {
            return response::error(&error);
        }
        response::finish_delete(
            self.client()
                .delete(&format!("/webhooks/{}", params.id))
                .await,
            "Webhook",
        )
    }

    #[tool(
        name = "taiga_webhooks_test",
        description = "Send a test payload to a webhook.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn webhooks_test(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/webhooks/{}/test", params.id), &Value::Null)
                .await,
            "Test payload sent.",
        )
    }

    #[tool(
        name = "taiga_webhooklogs_list",
        description = "List webhook delivery logs, optionally filtered by webhook.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn webhooklogs_list(
        &self,
        Parameters(params): Parameters<WebhookLogListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert_opt("webhook", params.webhook);
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            "/webhooklogs",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_webhooklogs_get",
        description = "Get a webhook delivery log by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn webhooklogs_get(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/webhooklogs/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_webhooklogs_resend",
        description = "Resend a failed webhook delivery.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn webhooklogs_resend(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/webhooklogs/{}/resend", params.id), &Value::Null)
                .await,
            "Webhook delivery resent.",
        )
    }
}
