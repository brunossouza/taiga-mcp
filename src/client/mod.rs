//! Thin, typed-enough wrapper around the Taiga REST API v1.

pub mod auth;
pub mod pagination;

use std::collections::BTreeMap;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use reqwest::header::{ACCEPT_LANGUAGE, AUTHORIZATION};
use reqwest::{Client, Method, Response, StatusCode};
use serde_json::Value;

use crate::config::{AuthMode, Config};
use crate::error::{TaigaError, truncate_body};

pub use auth::AuthClient;
pub use pagination::Pagination;

/// Query string builder that mirrors Taiga's conventions.
#[derive(Debug, Clone, Default)]
pub struct Query {
    pairs: Vec<(String, String)>,
}

impl Query {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, key: impl Into<String>, value: impl ToString) -> &mut Self {
        self.pairs.push((key.into(), value.to_string()));
        self
    }

    pub fn insert_opt<V: ToString>(&mut self, key: &str, value: Option<V>) -> &mut Self {
        if let Some(value) = value {
            self.insert(key, value);
        }
        self
    }

    /// Array values are joined with commas, as Taiga expects for `tags` and friends.
    pub fn insert_list<I, S>(&mut self, key: &str, values: I) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: ToString,
    {
        let joined = values
            .into_iter()
            .map(|value| value.to_string())
            .collect::<Vec<_>>()
            .join(",");
        if !joined.is_empty() {
            self.insert(key, joined);
        }
        self
    }

    /// Flattens the `filters` escape hatch (`status__is_closed`, `assigned_to`, ...).
    pub fn insert_filters(&mut self, filters: &BTreeMap<String, Value>) -> &mut Self {
        for (key, value) in filters {
            match value {
                Value::Null => {}
                Value::Array(items) => {
                    let joined = items
                        .iter()
                        .filter_map(scalar_to_string)
                        .collect::<Vec<_>>()
                        .join(",");
                    if !joined.is_empty() {
                        self.insert(key.clone(), joined);
                    }
                }
                other => {
                    if let Some(text) = scalar_to_string(other) {
                        self.insert(key.clone(), text);
                    }
                }
            }
        }
        self
    }

    pub fn is_empty(&self) -> bool {
        self.pairs.is_empty()
    }

    pub fn pairs(&self) -> &[(String, String)] {
        &self.pairs
    }
}

fn scalar_to_string(value: &Value) -> Option<String> {
    match value {
        Value::String(text) => Some(text.clone()),
        Value::Bool(flag) => Some(flag.to_string()),
        Value::Number(number) => Some(number.to_string()),
        Value::Null | Value::Array(_) | Value::Object(_) => None,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Verb {
    Get,
    Post,
    Put,
    Patch,
    Delete,
}

impl Verb {
    fn as_str(self) -> &'static str {
        match self {
            Self::Get => "GET",
            Self::Post => "POST",
            Self::Put => "PUT",
            Self::Patch => "PATCH",
            Self::Delete => "DELETE",
        }
    }

    fn method(self) -> Method {
        match self {
            Self::Get => Method::GET,
            Self::Post => Method::POST,
            Self::Put => Method::PUT,
            Self::Patch => Method::PATCH,
            Self::Delete => Method::DELETE,
        }
    }

    /// Only idempotent verbs are retried on transient failures.
    fn idempotent(self) -> bool {
        matches!(self, Self::Get | Self::Put | Self::Delete)
    }
}

/// A Taiga API response with pagination metadata.
#[derive(Debug, Clone)]
pub struct ApiResponse {
    pub status: u16,
    pub pagination: Option<Pagination>,
    pub data: Value,
}

/// HTTP client for the Taiga API.
pub struct TaigaClient {
    http: Client,
    base_url: String,
    auth: AuthClient,
    language: Option<String>,
    page_size: u32,
    max_retries: u32,
    max_response_bytes: usize,
    semaphore: tokio::sync::Semaphore,
}

impl TaigaClient {
    pub fn new(config: &Config) -> Result<Self, TaigaError> {
        let http = Client::builder()
            .timeout(config.timeout)
            .connect_timeout(Duration::from_secs(10))
            .user_agent(concat!("taiga-mcp/", env!("CARGO_PKG_VERSION")))
            .gzip(true)
            .build()?;

        let auth = AuthClient::new(&http, &config.base_url, config.auth.clone());

        if config.base_url.starts_with("http://") && !matches!(config.auth, AuthMode::Anonymous) {
            tracing::warn!(
                "TAIGA_URL uses plain http://; credentials and tokens will be sent unencrypted"
            );
        }

        Ok(Self {
            http,
            base_url: config.base_url.trim_end_matches('/').to_string(),
            auth,
            language: config.language.clone(),
            page_size: config.page_size,
            max_retries: config.max_retries,
            max_response_bytes: config.max_response_bytes,
            semaphore: tokio::sync::Semaphore::new(config.concurrency),
        })
    }

    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    pub async fn get(&self, path: &str, query: &Query) -> Result<ApiResponse, TaigaError> {
        self.request(Verb::Get, path, query, None).await
    }

    pub async fn post(&self, path: &str, body: &Value) -> Result<ApiResponse, TaigaError> {
        self.request(Verb::Post, path, &Query::new(), Some(body))
            .await
    }

    pub async fn patch(&self, path: &str, body: &Value) -> Result<ApiResponse, TaigaError> {
        self.request(Verb::Patch, path, &Query::new(), Some(body))
            .await
    }

    /// POST with query parameters and an optional body.
    pub async fn post_query(
        &self,
        path: &str,
        query: &Query,
        body: &Value,
    ) -> Result<ApiResponse, TaigaError> {
        let body = if body.is_null() { None } else { Some(body) };
        self.request(Verb::Post, path, query, body).await
    }

    pub async fn delete(&self, path: &str) -> Result<ApiResponse, TaigaError> {
        self.delete_query(path, &Query::new()).await
    }

    /// DELETE with query parameters.
    pub async fn delete_query(&self, path: &str, query: &Query) -> Result<ApiResponse, TaigaError> {
        self.request(Verb::Delete, path, query, None).await
    }

    /// Fetches every page of a list endpoint, up to `max_pages`.
    pub async fn get_all(
        &self,
        path: &str,
        query: &Query,
        max_pages: usize,
    ) -> Result<Value, TaigaError> {
        let mut collected = Vec::new();
        let mut page = 1u64;
        loop {
            let mut page_query = query.clone();
            page_query.insert("page", page);
            page_query.insert("page_size", self.page_size);
            let response = self.get(path, &page_query).await?;
            let pagination = response.pagination.clone();
            let items = match response.data {
                Value::Array(items) => items,
                other => return Ok(other),
            };
            let received = items.len();
            collected.extend(items);

            let has_next = pagination.as_ref().and_then(|p| p.next.as_ref()).is_some();
            let reached_count = pagination
                .as_ref()
                .and_then(|p| p.count)
                .is_some_and(|count| collected.len() as u64 >= count);

            if received == 0 || reached_count || (!has_next && received < self.page_size as usize) {
                break;
            }
            if page as usize >= max_pages {
                tracing::warn!(
                    max_pages,
                    "pagination cap reached, returning partial results"
                );
                break;
            }
            page += 1;
        }
        Ok(Value::Array(collected))
    }

    pub async fn post_multipart(
        &self,
        path: &str,
        form: reqwest::multipart::Form,
    ) -> Result<ApiResponse, TaigaError> {
        let url = self.build_url(path, &Query::new())?;
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|_| TaigaError::Config("client is shutting down".into()))?;
        let token = self.auth.token().await?;
        let mut request = self.http.post(url).multipart(form);
        if let Some(token) = token {
            request = request.header(AUTHORIZATION, self.authorization_header(&token));
        }
        if let Some(language) = &self.language {
            request = request.header(ACCEPT_LANGUAGE, language);
        }
        let response = request.send().await?;
        let status = response.status();
        self.parse_response(Verb::Post, path, status, response)
            .await
    }

    async fn request(
        &self,
        verb: Verb,
        path: &str,
        query: &Query,
        body: Option<&Value>,
    ) -> Result<ApiResponse, TaigaError> {
        let url = self.build_url(path, query)?;
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|_| TaigaError::Config("client is shutting down".into()))?;

        let mut token = self.auth.token().await?;
        let mut attempt: u32 = 0;
        let mut refreshed = false;

        loop {
            let mut request = self.http.request(verb.method(), url.clone());
            if let Some(token) = token.as_deref() {
                request = request.header(AUTHORIZATION, self.authorization_header(token));
            }
            if let Some(language) = &self.language {
                request = request.header(ACCEPT_LANGUAGE, language);
            }
            if let Some(body) = body {
                request = request.json(body);
            }

            let response = request.send().await?;
            let status = response.status();

            if status == StatusCode::UNAUTHORIZED && !refreshed {
                refreshed = true;
                token = self.auth.refresh_after_unauthorized().await?;
                tracing::debug!("retrying {} {} after token refresh", verb.as_str(), path);
                continue;
            }

            let retryable = status == StatusCode::TOO_MANY_REQUESTS
                || (status.is_server_error() && verb.idempotent());
            if retryable && attempt < self.max_retries {
                let wait = retry_after(&response).unwrap_or_else(|| backoff(attempt));
                tracing::warn!(
                    status = status.as_u16(),
                    attempt,
                    wait_ms = wait.as_millis(),
                    "transient Taiga failure, retrying"
                );
                tokio::time::sleep(wait).await;
                attempt += 1;
                continue;
            }

            return self.parse_response(verb, path, status, response).await;
        }
    }

    fn authorization_header(&self, token: &str) -> String {
        let scheme = self
            .auth
            .scheme()
            .map_or("Bearer", crate::config::TokenScheme::as_str);
        format!("{scheme} {token}")
    }

    fn build_url(&self, path: &str, query: &Query) -> Result<reqwest::Url, TaigaError> {
        let separator = if path.starts_with('/') { "" } else { "/" };
        let raw = format!("{}{separator}{path}", self.base_url);
        let mut url = reqwest::Url::parse(&raw)
            .map_err(|error| TaigaError::Config(format!("invalid URL '{raw}': {error}")))?;
        if !query.is_empty() {
            let mut pairs = url.query_pairs_mut();
            for (key, value) in query.pairs() {
                pairs.append_pair(key, value);
            }
        }
        Ok(url)
    }

    async fn parse_response(
        &self,
        verb: Verb,
        path: &str,
        status: StatusCode,
        mut response: Response,
    ) -> Result<ApiResponse, TaigaError> {
        let pagination = Pagination::from_headers(response.headers());
        if let Some(length) = response.content_length()
            && length > self.max_response_bytes as u64
        {
            return Err(TaigaError::TooLarge(format!(
                "{} {} returned {length} bytes (limit {})",
                verb.as_str(),
                path,
                self.max_response_bytes
            )));
        }
        // Enforce the cap while streaming the body so an oversized (or compressed)
        // response is never buffered in full before being rejected.
        let mut bytes = Vec::new();
        while let Some(chunk) = response.chunk().await? {
            let total = bytes.len().saturating_add(chunk.len());
            if total > self.max_response_bytes {
                return Err(TaigaError::TooLarge(format!(
                    "{} {} exceeded {} bytes (limit {})",
                    verb.as_str(),
                    path,
                    total,
                    self.max_response_bytes
                )));
            }
            bytes.extend_from_slice(&chunk);
        }

        if status == StatusCode::CONFLICT {
            let body = String::from_utf8_lossy(&bytes);
            return Err(TaigaError::conflict(verb.as_str(), path, &body));
        }

        if !status.is_success() {
            let body = String::from_utf8_lossy(&bytes);
            return Err(TaigaError::api(status.as_u16(), verb.as_str(), path, &body));
        }

        let data = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).map_err(|error| {
                let body = String::from_utf8_lossy(&bytes);
                TaigaError::Decode(format!(
                    "{error} while decoding {} {}: {}",
                    verb.as_str(),
                    path,
                    truncate_body(&body)
                ))
            })?
        };

        Ok(ApiResponse {
            status: status.as_u16(),
            pagination,
            data,
        })
    }
}

fn retry_after(response: &Response) -> Option<Duration> {
    let value = response
        .headers()
        .get(reqwest::header::RETRY_AFTER)?
        .to_str()
        .ok()?;
    value
        .trim()
        .parse::<u64>()
        .ok()
        .map(|seconds| Duration::from_secs(seconds.min(30)))
}

fn backoff(attempt: u32) -> Duration {
    let base = 250u64.saturating_mul(1u64 << attempt.min(4)).min(4_000);
    let jitter = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |elapsed| u64::from(elapsed.subsec_nanos()) % 100);
    Duration::from_millis(base + jitter)
}
