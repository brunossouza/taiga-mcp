//! Wiki page and wiki link tools.

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::CallToolResult;
use rmcp::{tool, tool_router};
use serde_json::Value;

use crate::client::Query;
use crate::mcp::params::{
    AttachmentsListParams, IdParams, WatchParams, WikiCreateParams, WikiLinkCreateParams,
    WikiLinkListParams, WikiLinkUpdateParams, WikiListParams, WikiSlugParams, WikiUpdateParams,
};
use crate::mcp::{TaigaServer, response};
use crate::tools::{body, fetch_list, object, opt_value, update_body, with_filters};

#[tool_router(router = wiki_router, vis = "pub(crate)")]
impl TaigaServer {
    #[tool(
        name = "taiga_wiki_list",
        description = "List wiki pages of a project with pagination."
    )]
    pub async fn wiki_list(
        &self,
        Parameters(params): Parameters<WikiListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert_opt("project", params.project);
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            "/wiki",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_wiki_create",
        description = "Create a wiki page with markdown content."
    )]
    pub async fn wiki_create(
        &self,
        Parameters(params): Parameters<WikiCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(self.client().post("/wiki", &body(&params)).await)
    }

    #[tool(name = "taiga_wiki_get", description = "Get a wiki page by id.")]
    pub async fn wiki_get(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/wiki/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_wiki_get_by_slug",
        description = "Get a wiki page by slug inside a project."
    )]
    pub async fn wiki_get_by_slug(
        &self,
        Parameters(params): Parameters<WikiSlugParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("slug", &params.slug)
            .insert("project", params.project);
        response::finish(self.client().get("/wiki/by_slug", &query).await)
    }

    #[tool(
        name = "taiga_wiki_update",
        description = "Partially update a wiki page. `version` must be current."
    )]
    pub async fn wiki_update(
        &self,
        Parameters(params): Parameters<WikiUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .patch(&format!("/wiki/{}", params.id), &update_body(body(&params)))
                .await,
        )
    }

    #[tool(
        name = "taiga_wiki_delete",
        description = "Delete a wiki page. Requires TAIGA_ENABLE_DESTRUCTIVE=true."
    )]
    pub async fn wiki_delete(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_destructive() {
            return response::error(&error);
        }
        response::finish_delete(
            self.client().delete(&format!("/wiki/{}", params.id)).await,
            "Wiki page",
        )
    }

    #[tool(
        name = "taiga_wiki_watch",
        description = "Watch a wiki page. notify_level: 1 = all, 2 = involved, 3 = none."
    )]
    pub async fn wiki_watch(&self, Parameters(params): Parameters<WatchParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        let payload = object(vec![("notify_level", opt_value(&params.notify_level))]);
        response::finish_action(
            self.client()
                .post(&format!("/wiki/{}/watch", params.id), &payload)
                .await,
            "Now watching wiki page.",
        )
    }

    #[tool(
        name = "taiga_wiki_unwatch",
        description = "Stop watching a wiki page."
    )]
    pub async fn wiki_unwatch(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish_action(
            self.client()
                .post(&format!("/wiki/{}/unwatch", params.id), &Value::Null)
                .await,
            "Stopped watching wiki page.",
        )
    }

    #[tool(name = "taiga_wiki_watchers", description = "List wiki page watchers.")]
    pub async fn wiki_watchers(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/wiki/{}/watchers", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_wiki_attachments_list",
        description = "List attachments of a wiki page."
    )]
    pub async fn wiki_attachments_list(
        &self,
        Parameters(params): Parameters<AttachmentsListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query
            .insert("project", params.project)
            .insert("object_id", params.object_id);
        fetch_list(
            self,
            "/wiki/attachments",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(
        name = "taiga_wiki_links_list",
        description = "List wiki navigation links of a project."
    )]
    pub async fn wiki_links_list(
        &self,
        Parameters(params): Parameters<WikiLinkListParams>,
    ) -> CallToolResult {
        let mut query = Query::new();
        query.insert_opt("project", params.project);
        let query = with_filters(query, &params.filters);
        fetch_list(
            self,
            "/wiki-links",
            query,
            params.page,
            params.page_size,
            params.all,
        )
        .await
    }

    #[tool(name = "taiga_wiki_links_create", description = "Create a wiki link.")]
    pub async fn wiki_links_create(
        &self,
        Parameters(params): Parameters<WikiLinkCreateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(self.client().post("/wiki-links", &body(&params)).await)
    }

    #[tool(name = "taiga_wiki_links_get", description = "Get a wiki link by id.")]
    pub async fn wiki_links_get(&self, Parameters(params): Parameters<IdParams>) -> CallToolResult {
        response::finish(
            self.client()
                .get(&format!("/wiki-links/{}", params.id), &Query::new())
                .await,
        )
    }

    #[tool(
        name = "taiga_wiki_links_update",
        description = "Partially update a wiki link."
    )]
    pub async fn wiki_links_update(
        &self,
        Parameters(params): Parameters<WikiLinkUpdateParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_write() {
            return response::error(&error);
        }
        response::finish(
            self.client()
                .patch(
                    &format!("/wiki-links/{}", params.id),
                    &update_body(body(&params)),
                )
                .await,
        )
    }

    #[tool(
        name = "taiga_wiki_links_delete",
        description = "Delete a wiki link. Requires TAIGA_ENABLE_DESTRUCTIVE=true."
    )]
    pub async fn wiki_links_delete(
        &self,
        Parameters(params): Parameters<IdParams>,
    ) -> CallToolResult {
        if let Err(error) = self.policy().ensure_destructive() {
            return response::error(&error);
        }
        response::finish_delete(
            self.client()
                .delete(&format!("/wiki-links/{}", params.id))
                .await,
            "Wiki link",
        )
    }
}
