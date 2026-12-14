//! Custom attribute definitions and values for epics, user stories, tasks and issues.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::Value;

use crate::client::Query;
use crate::mcp::params::{
    CustomAttributeByIdParams, CustomAttributeCreateParams, CustomAttributeListParams,
    CustomAttributeUpdateParams, CustomAttributeValuesParams, CustomAttributeValuesUpdateParams,
};
use crate::mcp::{TaigaServer, response};
use crate::tools::{fetch_list, object, opt_value, with_filters};

#[tool_router(router = custom_attributes_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_custom_attributes_list",
        description = "List custom attribute definitions for epic, userstory, task or issue.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn custom_attributes_list(
        &self,
        Parameters(params): Parameters<CustomAttributeListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert_opt("project", params.project);
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            params.entity.definitions(),
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_custom_attributes_create",
        description = "Create a custom attribute definition for an entity.",
        annotations(
            read_only_hint = false,
            destructive_hint = false,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn custom_attributes_create(
        &self,
        Parameters(params): Parameters<CustomAttributeCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![
            ("project", Value::from(params.project)),
            ("name", Value::String(params.name)),
            ("description", opt_value(&params.description)),
            ("order", opt_value(&params.order)),
            ("type", opt_value(&params.attribute_type)),
        ]);
        response::finish(
            self.client()
                .post(params.entity.definitions(), &payload)
                .await,
        )
    }

    #[tool(
        name = "taiga_custom_attributes_get",
        description = "Get a custom attribute definition by id.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn custom_attributes_get(
        &self,
        Parameters(params): Parameters<CustomAttributeByIdParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(
                    &format!("{}/{}", params.entity.definitions(), params.id),
                    &Query::new(),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_custom_attributes_update",
        description = "Partially update a custom attribute definition.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn custom_attributes_update(
        &self,
        Parameters(params): Parameters<CustomAttributeUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![
            ("name", opt_value(&params.name)),
            ("description", opt_value(&params.description)),
            ("order", opt_value(&params.order)),
            ("type", opt_value(&params.attribute_type)),
        ]);
        response::finish(
            self.client()
                .patch(
                    &format!("{}/{}", params.entity.definitions(), params.id),
                    &payload,
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_custom_attributes_delete",
        description = "Delete a custom attribute definition. Requires TAIGA_ENABLE_DESTRUCTIVE=true.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn custom_attributes_delete(
        &self,
        Parameters(params): Parameters<CustomAttributeByIdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_destructive() {
            return response::error(&error);
        }
        response::finish_delete(
            self.client()
                .delete(&format!("{}/{}", params.entity.definitions(), params.id))
                .await,
            "Custom attribute",
        )
    }

    #[tool(
        name = "taiga_custom_attributes_values_get",
        description = "Get the custom attribute values of a specific epic, user story, task or issue.",
        annotations(
            read_only_hint = true,
            destructive_hint = false,
            idempotent_hint = true,
            open_world_hint = true
        )
    )]
    pub async fn custom_attributes_values_get(
        &self,
        Parameters(params): Parameters<CustomAttributeValuesParams>,
    ) -> CallToolResult {
        response::finish(
            self.client()
                .get(
                    &format!("{}/{}", params.entity.values(), params.id),
                    &Query::new(),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_custom_attributes_values_update",
        description = "Update custom attribute values. `version` must be current.",
        annotations(
            read_only_hint = false,
            destructive_hint = true,
            idempotent_hint = false,
            open_world_hint = true
        )
    )]
    pub async fn custom_attributes_values_update(
        &self,
        Parameters(params): Parameters<CustomAttributeValuesUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![
            ("version", Value::from(params.version)),
            (
                "attributes_values",
                serde_json::to_value(&params.attributes_values).unwrap_or(Value::Null),
            ),
            ("description", opt_value(&params.description)),
        ]);
        response::finish(
            self.client()
                .patch(
                    &format!("{}/{}", params.entity.values(), params.id),
                    &payload,
                )
                .await,
        )
    }
}
