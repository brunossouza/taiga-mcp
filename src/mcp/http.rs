//! Streamable HTTP transport.

use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;
use rmcp::transport::streamable_http_server::session::local::LocalSessionManager;
use rmcp::transport::streamable_http_server::{StreamableHttpServerConfig, StreamableHttpService};

use crate::mcp::TaigaServer;

/// Builds the transport configuration used by [`http_router`].
///
/// Origin validation is enforced with an empty allowlist, so browser requests
/// carrying an `Origin` header are rejected (non-browser MCP clients are
/// unaffected).
pub fn build_config(
    allowed_hosts: Vec<String>,
    max_body_bytes: usize,
) -> StreamableHttpServerConfig {
    StreamableHttpServerConfig::default()
        .with_allowed_hosts(allowed_hosts)
        .with_max_request_body_bytes(max_body_bytes)
        .enforce_origin_validation()
}

/// Builds the axum router exposing MCP at `/mcp`.
pub fn http_router(server: TaigaServer, config: StreamableHttpServerConfig) -> Router {
    let service: StreamableHttpService<TaigaServer, LocalSessionManager> =
        StreamableHttpService::new(
            move || Ok(server.clone()),
            Arc::new(LocalSessionManager::default()),
            config,
        );
    Router::new().nest_service("/mcp", service)
}

/// Serves MCP over Streamable HTTP until a shutdown signal arrives.
pub async fn serve_http(
    server: TaigaServer,
    bind: SocketAddr,
    allowed_hosts: Vec<String>,
    max_body_bytes: usize,
) -> anyhow::Result<()> {
    let router = http_router(server, build_config(allowed_hosts, max_body_bytes));
    let listener = tokio::net::TcpListener::bind(bind).await?;
    let address = listener.local_addr()?;
    tracing::info!(%address, "serving streamable HTTP at /mcp");

    axum::serve(listener, router)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    tracing::info!("http server stopped");
    Ok(())
}

/// Hosts accepted by default: the bind host (unless it is a wildcard) plus loopback.
pub fn default_allowed_hosts(bind: &SocketAddr) -> Vec<String> {
    let mut hosts = vec![
        "localhost".to_string(),
        "127.0.0.1".to_string(),
        "::1".to_string(),
    ];
    let host = bind.ip().to_string();
    if !bind.ip().is_unspecified() && !hosts.contains(&host) {
        hosts.push(host);
    }
    hosts
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::warn!(%error, "could not install SIGTERM handler");
                std::future::pending::<()>().await;
            }
        }
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutdown signal received");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_hosts_include_bind_address() {
        let bind: SocketAddr = "192.168.1.10:8080".parse().unwrap();
        let hosts = default_allowed_hosts(&bind);
        assert!(hosts.contains(&"192.168.1.10".to_string()));
        assert!(hosts.contains(&"localhost".to_string()));
    }

    #[test]
    fn wildcard_bind_does_not_add_zero_host() {
        let bind: SocketAddr = "0.0.0.0:8080".parse().unwrap();
        let hosts = default_allowed_hosts(&bind);
        assert!(!hosts.contains(&"0.0.0.0".to_string()));
    }
}
