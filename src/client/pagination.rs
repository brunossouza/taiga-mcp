//! Parsing of Taiga's `x-pagination-*` response headers.

use reqwest::header::HeaderMap;
use serde::Serialize;

/// Pagination metadata returned by Taiga on list endpoints.
#[derive(Debug, Clone, Default, Serialize)]
pub struct Pagination {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paginated: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_size: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub count: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub current_page: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub previous: Option<String>,
}

impl Pagination {
    /// Returns `None` when the response is not paginated.
    pub fn from_headers(headers: &HeaderMap) -> Option<Self> {
        let paginated = headers
            .get("x-paginated")
            .and_then(|value| value.to_str().ok())
            .map(|value| value.trim().eq_ignore_ascii_case("true"))?;
        if !paginated {
            return None;
        }
        Some(Self {
            paginated: Some(true),
            page_size: number(headers, "x-paginated-by"),
            count: number(headers, "x-pagination-count"),
            current_page: number(headers, "x-pagination-current"),
            next: text(headers, "x-pagination-next"),
            previous: text(headers, "x-pagination-prev"),
        })
    }
}

fn number(headers: &HeaderMap, name: &str) -> Option<u64> {
    text(headers, name).and_then(|value| value.parse().ok())
}

fn text(headers: &HeaderMap, name: &str) -> Option<String> {
    headers
        .get(name)
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;
    use reqwest::header::{HeaderMap, HeaderValue};

    #[test]
    fn parses_paginated_headers() {
        let mut headers = HeaderMap::new();
        headers.insert("x-paginated", HeaderValue::from_static("true"));
        headers.insert("x-paginated-by", HeaderValue::from_static("30"));
        headers.insert("x-pagination-count", HeaderValue::from_static("91"));
        headers.insert("x-pagination-current", HeaderValue::from_static("2"));
        headers.insert("x-pagination-next", HeaderValue::from_static("3"));
        headers.insert("x-pagination-prev", HeaderValue::from_static("1"));

        let pagination = Pagination::from_headers(&headers).expect("paginated");
        assert_eq!(pagination.page_size, Some(30));
        assert_eq!(pagination.count, Some(91));
        assert_eq!(pagination.current_page, Some(2));
        assert_eq!(pagination.next.as_deref(), Some("3"));
        assert_eq!(pagination.previous.as_deref(), Some("1"));
    }

    #[test]
    fn returns_none_when_not_paginated() {
        let mut headers = HeaderMap::new();
        headers.insert("x-paginated", HeaderValue::from_static("false"));
        assert!(Pagination::from_headers(&headers).is_none());
    }
}
