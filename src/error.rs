//! Error types for the Taiga client and tool layer.

/// Maximum number of characters of an upstream body kept in an error message.
const MAX_BODY_CHARS: usize = 600;

/// Truncates a response body so error messages stay readable and safe to log.
pub fn truncate_body(body: &str) -> String {
    let trimmed = body.trim();
    if trimmed.chars().count() <= MAX_BODY_CHARS {
        return trimmed.to_string();
    }
    let mut out = String::with_capacity(MAX_BODY_CHARS + 3);
    for ch in trimmed.chars().take(MAX_BODY_CHARS) {
        out.push(ch);
    }
    out.push_str("...");
    out
}

/// Every failure mode surfaced by the server.
#[derive(Debug, thiserror::Error)]
pub enum TaigaError {
    #[error("configuration error: {0}")]
    Config(String),

    #[error("authentication failed: {message}")]
    Auth { message: String },

    #[error("network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("Taiga API error {status} ({method} {path}): {body}")]
    Api {
        status: u16,
        method: String,
        path: String,
        body: String,
    },

    #[error(
        "version conflict ({method} {path}): the object was modified by someone else. \
         Fetch it again and retry with the current `version` value. Details: {body}"
    )]
    Conflict {
        method: String,
        path: String,
        body: String,
    },

    #[error("invalid response from Taiga: {0}")]
    Decode(String),

    #[error("blocked by policy: {0}")]
    Policy(String),

    #[error("upload error: {0}")]
    Upload(String),

    #[error("response too large: {0}")]
    TooLarge(String),
}

impl TaigaError {
    pub fn auth(message: impl Into<String>) -> Self {
        Self::Auth {
            message: message.into(),
        }
    }

    pub fn api(status: u16, method: &str, path: &str, body: &str) -> Self {
        Self::Api {
            status,
            method: method.to_string(),
            path: path.to_string(),
            body: truncate_body(body),
        }
    }

    pub fn conflict(method: &str, path: &str, body: &str) -> Self {
        Self::Conflict {
            method: method.to_string(),
            path: path.to_string(),
            body: truncate_body(body),
        }
    }

    pub fn policy(message: impl Into<String>) -> Self {
        Self::Policy(message.into())
    }

    /// Whether repeating the request could succeed.
    pub fn is_retryable(&self) -> bool {
        match self {
            Self::Api { status, .. } => *status == 429 || (500..600).contains(status),
            _ => false,
        }
    }
}

/// Renders a redacted, single-line summary for logs.
pub fn redact(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars().take(120) {
        match ch {
            '\n' | '\r' => out.push(' '),
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncates_long_bodies_on_char_boundary() {
        let body = "á".repeat(MAX_BODY_CHARS + 10);
        let out = truncate_body(&body);
        assert!(out.ends_with("..."));
        assert_eq!(out.chars().count(), MAX_BODY_CHARS + 3);
    }

    #[test]
    fn keeps_short_bodies_intact() {
        assert_eq!(truncate_body("  hello  "), "hello");
    }

    #[test]
    fn retryable_only_for_5xx_and_429() {
        assert!(TaigaError::api(503, "GET", "/x", "").is_retryable());
        assert!(TaigaError::api(429, "GET", "/x", "").is_retryable());
        assert!(!TaigaError::api(400, "GET", "/x", "").is_retryable());
        assert!(
            !TaigaError::Conflict {
                method: "PATCH".into(),
                path: "/x".into(),
                body: String::new(),
            }
            .is_retryable()
        );
    }
}
