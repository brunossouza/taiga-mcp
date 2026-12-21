//! Environment-driven configuration.

use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::time::Duration;

use crate::error::TaigaError;

/// How the `Authorization` header is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenScheme {
    /// `Authorization: Bearer <token>`
    Bearer,
    /// `Authorization: Application <token>`
    Application,
}

impl TokenScheme {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Bearer => "Bearer",
            Self::Application => "Application",
        }
    }

    fn parse(raw: &str) -> Result<Self, TaigaError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "bearer" => Ok(Self::Bearer),
            "application" => Ok(Self::Application),
            other => Err(TaigaError::Config(format!(
                "TAIGA_TOKEN_TYPE must be 'bearer' or 'application', got '{other}'"
            ))),
        }
    }
}

/// Credentials used to authenticate against Taiga.
#[derive(Clone)]
pub enum AuthMode {
    /// Username/password login with automatic token refresh.
    Password { username: String, password: String },
    /// Pre-issued token, never refreshed.
    StaticToken { token: String, scheme: TokenScheme },
    /// No credentials (only public endpoints will work).
    Anonymous,
}

impl fmt::Debug for AuthMode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Password { username, .. } => f
                .debug_struct("Password")
                .field("username", username)
                .field("password", &"<redacted>")
                .finish(),
            Self::StaticToken { scheme, .. } => f
                .debug_struct("StaticToken")
                .field("token", &"<redacted>")
                .field("scheme", scheme)
                .finish(),
            Self::Anonymous => f.write_str("Anonymous"),
        }
    }
}

/// Which set of tools is exposed to the MCP client.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Toolset {
    /// Projects, user stories, tasks and issues only.
    Core,
    /// Every tool compiled into the server.
    Full,
}

impl Toolset {
    fn parse(raw: &str) -> Result<Self, TaigaError> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "core" => Ok(Self::Core),
            "full" => Ok(Self::Full),
            other => Err(TaigaError::Config(format!(
                "TAIGA_TOOLSET must be 'core' or 'full', got '{other}'"
            ))),
        }
    }
}

/// Fully resolved server configuration.
#[derive(Clone)]
pub struct Config {
    /// Base URL including the `/api/v1` suffix.
    pub base_url: String,
    pub auth: AuthMode,
    pub language: Option<String>,
    pub timeout: Duration,
    pub page_size: u32,
    pub max_retries: u32,
    pub concurrency: usize,
    pub max_response_bytes: usize,
    pub max_pagination_pages: usize,
    pub max_upload_bytes: u64,
    pub allowed_upload_dirs: Vec<PathBuf>,
    pub toolset: Toolset,
    pub read_only: bool,
    pub allow_destructive: bool,
    pub disabled_tools: Vec<String>,
}

impl fmt::Debug for Config {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Config")
            .field("base_url", &self.base_url)
            .field("auth", &self.auth)
            .field("language", &self.language)
            .field("timeout", &self.timeout)
            .field("page_size", &self.page_size)
            .field("max_retries", &self.max_retries)
            .field("concurrency", &self.concurrency)
            .field("toolset", &self.toolset)
            .field("read_only", &self.read_only)
            .field("allow_destructive", &self.allow_destructive)
            .field("disabled_tools", &self.disabled_tools)
            .finish_non_exhaustive()
    }
}

impl Config {
    /// Reads the configuration from the process environment.
    pub fn from_env() -> Result<Self, TaigaError> {
        // Skip non-UTF-8 variables instead of panicking; config values are expected to be UTF-8.
        let map: BTreeMap<String, String> = std::env::vars_os()
            .filter_map(|(key, value)| Some((key.into_string().ok()?, value.into_string().ok()?)))
            .collect();
        Self::from_map(&map)
    }

    /// Reads the configuration from an arbitrary map (used by tests).
    pub fn from_map(map: &BTreeMap<String, String>) -> Result<Self, TaigaError> {
        let raw_url = var(map, "TAIGA_URL").ok_or_else(|| {
            TaigaError::Config("TAIGA_URL is required (e.g. https://taiga.example.com)".into())
        })?;
        let base_url = normalize_base_url(raw_url)?;

        let auth = if let Some(token) = var(map, "TAIGA_API_TOKEN") {
            let scheme =
                var(map, "TAIGA_TOKEN_TYPE").map_or(Ok(TokenScheme::Bearer), TokenScheme::parse)?;
            AuthMode::StaticToken {
                token: token.to_string(),
                scheme,
            }
        } else if let (Some(username), Some(password)) =
            (var(map, "TAIGA_USERNAME"), var(map, "TAIGA_PASSWORD"))
        {
            AuthMode::Password {
                username: username.to_string(),
                password: password.to_string(),
            }
        } else {
            return Err(TaigaError::Config(
                "provide TAIGA_USERNAME + TAIGA_PASSWORD or TAIGA_API_TOKEN".into(),
            ));
        };

        let page_size = num(map, "TAIGA_PAGE_SIZE")?.unwrap_or(50).clamp(1, 500);
        let timeout_secs = num(map, "TAIGA_TIMEOUT")?.unwrap_or(60).clamp(1, 600);
        let max_retries = num(map, "TAIGA_MAX_RETRIES")?.unwrap_or(2).min(10);
        let concurrency = num(map, "TAIGA_CONCURRENCY")?.unwrap_or(8).clamp(1, 64);

        let config = Self {
            base_url,
            auth,
            language: var(map, "TAIGA_LANGUAGE").map(ToString::to_string),
            timeout: Duration::from_secs(timeout_secs),
            page_size: page_size as u32,
            max_retries: max_retries as u32,
            concurrency: concurrency as usize,
            max_response_bytes: num(map, "TAIGA_MAX_RESPONSE_BYTES")?
                .map_or(8 * 1024 * 1024, |v| v as usize),
            max_pagination_pages: num(map, "TAIGA_MAX_PAGINATION_PAGES")?.unwrap_or(20) as usize,
            max_upload_bytes: num(map, "TAIGA_MAX_UPLOAD_BYTES")?.unwrap_or(10 * 1024 * 1024),
            allowed_upload_dirs: var(map, "TAIGA_ALLOWED_UPLOAD_DIRS")
                .map(|raw| {
                    raw.split(':')
                        .filter(|s| !s.is_empty())
                        .map(PathBuf::from)
                        .collect()
                })
                .unwrap_or_default(),
            toolset: var(map, "TAIGA_TOOLSET").map_or(Ok(Toolset::Full), Toolset::parse)?,
            read_only: flag(map, "TAIGA_READ_ONLY")?.unwrap_or(false),
            allow_destructive: flag(map, "TAIGA_ENABLE_DESTRUCTIVE")?.unwrap_or(false),
            disabled_tools: var(map, "TAIGA_DISABLED_TOOLS")
                .map(|raw| {
                    raw.split(',')
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(ToString::to_string)
                        .collect()
                })
                .unwrap_or_default(),
        };
        config.validate_disabled_tools()?;
        Ok(config)
    }

    pub(crate) fn validate_disabled_tools(&self) -> Result<(), TaigaError> {
        for name in &self.disabled_tools {
            if let Some(canonical) = name.strip_prefix("taiga_") {
                return Err(TaigaError::Config(format!(
                    "TAIGA_DISABLED_TOOLS does not accept the legacy name '{name}'; use '{canonical}'"
                )));
            }
        }
        Ok(())
    }

    /// Whether the given environment enables destructive operations.
    pub fn destructive_enabled(&self) -> bool {
        !self.read_only && self.allow_destructive
    }
}

fn var<'a>(map: &'a BTreeMap<String, String>, key: &str) -> Option<&'a str> {
    map.get(key).map(|s| s.trim()).filter(|s| !s.is_empty())
}

fn num(map: &BTreeMap<String, String>, key: &str) -> Result<Option<u64>, TaigaError> {
    var(map, key)
        .map(|raw| {
            raw.parse::<u64>().map_err(|_| {
                TaigaError::Config(format!("{key} must be a positive integer, got '{raw}'"))
            })
        })
        .transpose()
}

fn flag(map: &BTreeMap<String, String>, key: &str) -> Result<Option<bool>, TaigaError> {
    var(map, key).map(parse_bool).transpose()
}

fn parse_bool(raw: &str) -> Result<bool, TaigaError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "1" | "true" | "yes" | "on" => Ok(true),
        "0" | "false" | "no" | "off" => Ok(false),
        other => Err(TaigaError::Config(format!(
            "expected a boolean (true/false), got '{other}'"
        ))),
    }
}

fn normalize_base_url(raw: &str) -> Result<String, TaigaError> {
    let trimmed = raw.trim().trim_end_matches('/');
    if trimmed.is_empty() {
        return Err(TaigaError::Config("TAIGA_URL is empty".into()));
    }
    if !(trimmed.starts_with("http://") || trimmed.starts_with("https://")) {
        return Err(TaigaError::Config(format!(
            "TAIGA_URL must start with http:// or https://, got '{trimmed}'"
        )));
    }
    if trimmed.ends_with("/api/v1") {
        Ok(trimmed.to_string())
    } else {
        Ok(format!("{trimmed}/api/v1"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn base() -> BTreeMap<String, String> {
        BTreeMap::from([
            (
                "TAIGA_URL".to_string(),
                "https://taiga.example.com".to_string(),
            ),
            ("TAIGA_USERNAME".to_string(), "user".to_string()),
            ("TAIGA_PASSWORD".to_string(), "secret".to_string()),
        ])
    }

    #[test]
    fn appends_api_v1() {
        let cfg = Config::from_map(&base()).unwrap();
        assert_eq!(cfg.base_url, "https://taiga.example.com/api/v1");
    }

    #[test]
    fn keeps_existing_api_suffix() {
        let mut map = base();
        map.insert(
            "TAIGA_URL".into(),
            "https://taiga.example.com/api/v1/".into(),
        );
        let cfg = Config::from_map(&map).unwrap();
        assert_eq!(cfg.base_url, "https://taiga.example.com/api/v1");
    }

    #[test]
    fn supports_subpath_instances() {
        let mut map = base();
        map.insert("TAIGA_URL".into(), "https://host/taiga".into());
        let cfg = Config::from_map(&map).unwrap();
        assert_eq!(cfg.base_url, "https://host/taiga/api/v1");
    }

    #[test]
    fn static_token_takes_precedence() {
        let mut map = base();
        map.insert("TAIGA_API_TOKEN".into(), "tok".into());
        map.insert("TAIGA_TOKEN_TYPE".into(), "application".into());
        let cfg = Config::from_map(&map).unwrap();
        match cfg.auth {
            AuthMode::StaticToken { token, scheme } => {
                assert_eq!(token, "tok");
                assert_eq!(scheme, TokenScheme::Application);
            }
            other => panic!("unexpected auth mode: {other:?}"),
        }
    }

    #[test]
    fn requires_credentials() {
        let map = BTreeMap::from([("TAIGA_URL".to_string(), "https://t.example".to_string())]);
        assert!(Config::from_map(&map).is_err());
    }

    #[test]
    fn masks_secrets_in_debug() {
        let cfg = Config::from_map(&base()).unwrap();
        let rendered = format!("{cfg:?}");
        assert!(!rendered.contains("secret"));
        assert!(rendered.contains("<redacted>"));
    }

    #[test]
    fn parses_toolset_and_flags() {
        let mut map = base();
        map.insert("TAIGA_TOOLSET".into(), "core".into());
        map.insert("TAIGA_READ_ONLY".into(), "true".into());
        map.insert("TAIGA_DISABLED_TOOLS".into(), "a, b".into());
        let cfg = Config::from_map(&map).unwrap();
        assert_eq!(cfg.toolset, Toolset::Core);
        assert!(cfg.read_only);
        assert_eq!(cfg.disabled_tools, vec!["a".to_string(), "b".to_string()]);
    }

    #[test]
    fn rejects_legacy_disabled_tool_names() {
        let mut map = base();
        map.insert(
            "TAIGA_DISABLED_TOOLS".into(),
            "issues_delete, taiga_projects_delete".into(),
        );
        let error = Config::from_map(&map).unwrap_err().to_string();
        assert!(error.contains("TAIGA_DISABLED_TOOLS"));
        assert!(error.contains("taiga_projects_delete"));
        assert!(error.contains("use 'projects_delete'"));
    }

    #[test]
    fn rejects_bad_url() {
        let mut map = base();
        map.insert("TAIGA_URL".into(), "taiga.example.com".into());
        assert!(Config::from_map(&map).is_err());
    }
}
