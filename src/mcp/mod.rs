//! MCP server wiring for the Taiga tools.

pub mod http;
pub mod params;
pub mod policy;
pub mod response;

use std::sync::Arc;

use rmcp::handler::server::router::tool::ToolRouter;
use rmcp::tool_handler;

use crate::client::TaigaClient;
use crate::config::{Config, Toolset};
use crate::error::TaigaError;
use crate::tools::CORE_TOOLS;

pub use policy::Policy;

/// Resolves a legacy prefixed tool name to its canonical name.
pub(crate) fn canonical_tool_name(name: &str) -> &str {
    name.strip_prefix("taiga_").unwrap_or(name)
}

/// The MCP server: owns the Taiga client plus runtime policy.
#[derive(Clone)]
pub struct TaigaServer {
    client: Arc<TaigaClient>,
    policy: Arc<Policy>,
    config: Arc<Config>,
}

impl TaigaServer {
    pub fn new(config: Config) -> Result<Self, TaigaError> {
        let client = TaigaClient::new(&config)?;
        let policy = Policy::from_config(&config);
        Ok(Self {
            client: Arc::new(client),
            policy: Arc::new(policy),
            config: Arc::new(config),
        })
    }

    pub fn client(&self) -> &TaigaClient {
        &self.client
    }

    pub fn policy(&self) -> &Policy {
        &self.policy
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    /// Merges every domain router and applies toolset/allowlist filtering.
    pub fn tool_router(&self) -> ToolRouter<Self> {
        let mut router = ToolRouter::new();
        router.merge(Self::projects_router());
        router.merge(Self::userstories_router());
        router.merge(Self::tasks_router());
        router.merge(Self::issues_router());
        router.merge(Self::epics_router());
        router.merge(Self::milestones_router());
        router.merge(Self::wiki_router());
        router.merge(Self::memberships_router());
        router.merge(Self::roles_router());
        router.merge(Self::users_router());
        router.merge(Self::statuses_router());
        router.merge(Self::custom_attributes_router());
        router.merge(Self::resolver_router());
        router.merge(Self::search_router());
        router.merge(Self::timeline_router());
        router.merge(Self::history_router());
        router.merge(Self::webhooks_router());
        router.merge(Self::export_import_router());
        router.merge(Self::attachments_router());

        if self.config.toolset == Toolset::Core {
            let names: Vec<String> = router
                .list_all()
                .into_iter()
                .map(|tool| tool.name.to_string())
                .collect();
            for name in names {
                if !CORE_TOOLS.contains(&name.as_str()) {
                    router.disable_route(name);
                }
            }
        }

        for name in &self.config.disabled_tools {
            router.disable_route(canonical_tool_name(name).to_owned());
        }

        router
    }
}

#[tool_handler(
    router = self.tool_router(),
    name = "taiga-mcp",
    instructions = "Taiga project management tools (Taiga API v1).\n\n\
        Conventions:\n\
        - Tool names are <domain>_<action> (projects, userstories, tasks, issues).\n\
        - Updates require the current `version` of the object (optimistic concurrency control).\n\
          Call the matching *_get tool first and send its `version`. On a version conflict,\n\
          re-fetch the object and retry with the new version.\n\
        - List tools accept `page`, `page_size` and `all`. When the response is paginated it is\n\
          wrapped as {\"data\": [...], \"pagination\": {...}}.\n\
        - Any filter not modelled as a named field can be passed through `filters`, e.g.\n\
          {\"status__is_closed\": false, \"assigned_to\": 12}.\n\
        - Write tools fail when the server runs with TAIGA_READ_ONLY; delete tools additionally\n\
          require TAIGA_ENABLE_DESTRUCTIVE=true."
)]
impl rmcp::ServerHandler for TaigaServer {
    async fn call_tool(
        &self,
        mut request: rmcp::model::CallToolRequestParams,
        context: rmcp::service::RequestContext<rmcp::RoleServer>,
    ) -> Result<rmcp::model::CallToolResponse, rmcp::ErrorData> {
        request.name =
            std::borrow::Cow::Owned(canonical_tool_name(request.name.as_ref()).to_owned());
        let tool_call_context =
            rmcp::handler::server::tool::ToolCallContext::new(self, request, context);
        self.tool_router().call(tool_call_context).await
    }
}
