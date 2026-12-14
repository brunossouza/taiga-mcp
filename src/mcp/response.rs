//! Uniform tool responses: JSON on success, readable tool-level errors otherwise.

use rmcp::model::{CallToolResult, ContentBlock};
use serde_json::Value;

use crate::client::ApiResponse;
use crate::error::TaigaError;

/// Pretty-prints a JSON value as a text content block.
pub fn ok(value: Value) -> CallToolResult {
    let text = match value {
        Value::Null => "null".to_string(),
        other => serde_json::to_string_pretty(&other).unwrap_or_else(|_| other.to_string()),
    };
    CallToolResult::success(vec![ContentBlock::text(text)])
}

/// Plain confirmation message.
pub fn message(text: impl Into<String>) -> CallToolResult {
    CallToolResult::success(vec![ContentBlock::text(text.into())])
}

/// Tool-level error with a custom message, rendered by the MCP client.
pub fn error_message(text: impl Into<String>) -> CallToolResult {
    CallToolResult::error(vec![ContentBlock::text(text.into())])
}

/// Tool-level error, rendered by the MCP client.
pub fn error(error: &TaigaError) -> CallToolResult {
    error_message(error.to_string())
}

/// Converts a single-object API response into a tool result.
pub fn finish(result: Result<ApiResponse, TaigaError>) -> CallToolResult {
    match result {
        Ok(response) => ok(response.data),
        Err(err) => error(&err),
    }
}

/// Converts a list API response, keeping pagination metadata when present.
pub fn finish_list(result: Result<ApiResponse, TaigaError>) -> CallToolResult {
    match result {
        Ok(response) => match response.pagination {
            Some(pagination) => ok(serde_json::json!({
                "data": response.data,
                "pagination": pagination,
            })),
            None => ok(response.data),
        },
        Err(err) => error(&err),
    }
}

/// Confirmation for destructive calls.
pub fn finish_delete(result: Result<ApiResponse, TaigaError>, what: &str) -> CallToolResult {
    match result {
        Ok(_) => message(format!("{what} deleted successfully.")),
        Err(err) => error(&err),
    }
}

/// Confirmation for side-effect calls that return little or no body.
pub fn finish_action(result: Result<ApiResponse, TaigaError>, what: &str) -> CallToolResult {
    match result {
        Ok(response) if response.data.is_null() => message(what),
        Ok(response) => ok(response.data),
        Err(err) => error(&err),
    }
}
