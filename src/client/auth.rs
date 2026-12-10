//! Taiga authentication: username/password login, refresh and static tokens.

use reqwest::Client;
use serde::Deserialize;
use serde_json::json;
use tokio::sync::{Mutex, RwLock};

use crate::config::{AuthMode, TokenScheme};
use crate::error::{TaigaError, truncate_body};

#[derive(Debug, Clone)]
struct TokenState {
    token: String,
    refresh: Option<String>,
}

#[derive(Deserialize)]
struct LoginResponse {
    auth_token: String,
    #[serde(default)]
    refresh: Option<String>,
}

#[derive(Deserialize)]
struct RefreshResponse {
    auth_token: String,
    #[serde(default)]
    refresh: Option<String>,
}

/// Owns the auth token lifecycle for a single Taiga instance.
pub struct AuthClient {
    http: Client,
    base_url: String,
    mode: AuthMode,
    state: RwLock<Option<TokenState>>,
    /// Serializes login/refresh so concurrent tools do not stampede `/auth`.
    gate: Mutex<()>,
}

impl AuthClient {
    pub fn new(http: &Client, base_url: &str, mode: AuthMode) -> Self {
        Self {
            http: http.clone(),
            base_url: base_url.trim_end_matches('/').to_string(),
            mode,
            state: RwLock::new(None),
            gate: Mutex::new(()),
        }
    }

    /// Authorization scheme, if any credentials are configured.
    pub fn scheme(&self) -> Option<TokenScheme> {
        match &self.mode {
            AuthMode::Anonymous => None,
            AuthMode::StaticToken { scheme, .. } => Some(*scheme),
            AuthMode::Password { .. } => Some(TokenScheme::Bearer),
        }
    }

    /// Returns the current token, logging in on first use when needed.
    pub async fn token(&self) -> Result<Option<String>, TaigaError> {
        match &self.mode {
            AuthMode::Anonymous => Ok(None),
            AuthMode::StaticToken { token, .. } => Ok(Some(token.clone())),
            AuthMode::Password { .. } => {
                if let Some(cached) = self.cached().await {
                    return Ok(Some(cached));
                }
                Ok(Some(self.login().await?))
            }
        }
    }

    /// Called after a `401`: refreshes the token, falling back to a full login.
    pub async fn refresh_after_unauthorized(&self) -> Result<Option<String>, TaigaError> {
        match &self.mode {
            AuthMode::Anonymous => Ok(None),
            AuthMode::StaticToken { token, .. } => Ok(Some(token.clone())),
            AuthMode::Password { .. } => {
                let _guard = self.gate.lock().await;
                let refresh = self
                    .state
                    .read()
                    .await
                    .as_ref()
                    .and_then(|s| s.refresh.clone());
                if let Some(refresh) = refresh {
                    match self.do_refresh(&refresh).await {
                        Ok(state) => {
                            let token = state.token.clone();
                            self.store(state).await;
                            return Ok(Some(token));
                        }
                        Err(error) => {
                            tracing::warn!(%error, "token refresh failed, falling back to login");
                        }
                    }
                }
                let state = self.do_login().await?;
                let token = state.token.clone();
                self.store(state).await;
                Ok(Some(token))
            }
        }
    }

    async fn cached(&self) -> Option<String> {
        self.state.read().await.as_ref().map(|s| s.token.clone())
    }

    async fn store(&self, state: TokenState) {
        *self.state.write().await = Some(state);
    }

    async fn login(&self) -> Result<String, TaigaError> {
        let _guard = self.gate.lock().await;
        if let Some(cached) = self.cached().await {
            return Ok(cached);
        }
        let state = self.do_login().await?;
        let token = state.token.clone();
        self.store(state).await;
        Ok(token)
    }

    async fn do_login(&self) -> Result<TokenState, TaigaError> {
        let AuthMode::Password { username, password } = &self.mode else {
            return Err(TaigaError::auth(
                "login requested without password credentials",
            ));
        };
        let response = self
            .http
            .post(format!("{}/auth", self.base_url))
            .json(&json!({
                "type": "normal",
                "username": username,
                "password": password,
            }))
            .send()
            .await?;

        let status = response.status();
        let body = response.text().await?;
        if !status.is_success() {
            return Err(TaigaError::auth(format!(
                "login rejected with {}: {}",
                status.as_u16(),
                truncate_body(&body)
            )));
        }
        let parsed: LoginResponse = serde_json::from_str(&body)
            .map_err(|e| TaigaError::auth(format!("invalid login response: {e}")))?;
        Ok(TokenState {
            token: parsed.auth_token,
            refresh: parsed.refresh,
        })
    }

    async fn do_refresh(&self, refresh: &str) -> Result<TokenState, TaigaError> {
        let response = self
            .http
            .post(format!("{}/auth/refresh", self.base_url))
            .json(&json!({ "refresh": refresh }))
            .send()
            .await?;

        let status = response.status();
        let body = response.text().await?;
        if !status.is_success() {
            return Err(TaigaError::auth(format!(
                "refresh rejected with {}: {}",
                status.as_u16(),
                truncate_body(&body)
            )));
        }
        let parsed: RefreshResponse = serde_json::from_str(&body)
            .map_err(|e| TaigaError::auth(format!("invalid refresh response: {e}")))?;
        Ok(TokenState {
            token: parsed.auth_token,
            refresh: parsed.refresh.or_else(|| Some(refresh.to_string())),
        })
    }
}
