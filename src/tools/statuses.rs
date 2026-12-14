//! Generic tools for status-like taxonomies (statuses, types, priorities, severities, points).

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::Value;

use crate::client::Query;
use crate::mcp::params::{
    TaxonomyBulkOrderParams, TaxonomyByIdParams, TaxonomyCreateParams, TaxonomyDeleteParams,
    TaxonomyListParams, TaxonomyUpdateParams,
};
use crate::mcp::{TaigaServer, response};
use crate::tools::{body, fetch_list, object, opt_value, update_body, with_filters};

#[tool_router(router = statuses_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_statuses_list",
        description = "List a taxonomy: user_story_status, task_status, issue_status, issue_type, priority, severity or points.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn statuses_list(
        &self,
        Parameters(params): Parameters<TaxonomyListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert_opt("project", params.project);
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            params.resource.endpoint(),
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_statuses_create",
        description = "Create an entry in a taxonomy (statuses, types, priorities, severities, points).",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn statuses_create(
        &self,
        Parameters(params): Parameters<TaxonomyCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![
            ("project", Value::from(params.project)),
            ("name", Value::String(params.name)),
            ("color", opt_value(&params.color)),
            ("order", opt_value(&params.order)),
            ("is_closed", opt_value(&params.is_closed)),
            ("value", opt_value(&params.value)),
        ]);
        response::finish(
            self.client()
                .post(params.resource.endpoint(), &payload)
                .await,
        )
    }

    #[tool(
        name = "taiga_statuses_get",
        description = "Get an entry from a taxonomy by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn statuses_get(
        &self,
        Parameters(params): Parameters<TaxonomyByIdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(
                    &format!("{}/{}", params.resource.endpoint(), params.id),
                    &Query::new(),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_statuses_update",
        description = "Partially update an entry in a taxonomy.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn statuses_update(
        &self,
        Parameters(params): Parameters<TaxonomyUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![
            ("name", opt_value(&params.name)),
            ("color", opt_value(&params.color)),
            ("order", opt_value(&params.order)),
            ("is_closed", opt_value(&params.is_closed)),
            ("value", opt_value(&params.value)),
        ]);
        response::finish(
            self.client()
                .patch(
                    &format!("{}/{}", params.resource.endpoint(), params.id),
                    &update_body(body(&payload)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_statuses_delete",
        description = "Delete an entry from a taxonomy. Requires TAIGA_ENABLE_DESTRUCTIVE=true and `move_to` (Taiga's `moveTo`) to relocate items.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn statuses_delete(
        &self,
        Parameters(params): Parameters<TaxonomyDeleteParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_destructive() {
            return response::error(&error);
        }
        let mut query = Query::new();
        query.insert_opt("moveTo", params.move_to);
        response::finish_delete(
            self.client()
                .delete_query(
                    &format!("{}/{}", params.resource.endpoint(), params.id),
                    &query,
                )
                .await,
            "Taxonomy entry",
        )
    }

    #[tool(
        name = "taiga_statuses_bulk_update_order",
        description = "Reorder taxonomy entries using [id, order] pairs.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn statuses_bulk_update_order(
        &self,
        Parameters(params): Parameters<TaxonomyBulkOrderParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let mut payload = serde_json::Map::new();
        payload.insert("project".to_string(), Value::from(params.project));
        payload.insert(
            params.resource.bulk_field().to_string(),
            serde_json::to_value(&params.bulk_orders).unwrap_or(Value::Null),
        );
        response::finish(
            self.client()
                .post(
                    &format!("{}/bulk_update_order", params.resource.endpoint()),
                    &Value::Object(payload),
                )
                .await,
        )
    }
}
