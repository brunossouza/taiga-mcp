use std::net::SocketAddr;

use clap::{Parser, ValueEnum};
use rmcp::ServiceExt;
use rmcp::transport::stdio;

use taiga_mcp::mcp::http;
use taiga_mcp::{Config, TaigaServer};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Transport {
    /// Newline-delimited JSON-RPC over stdin/stdout.
    Stdio,
    /// Streamable HTTP served at `/mcp`.
    Http,
}

#[derive(Debug, Parser)]
#[command(
    name = "taiga-mcp",
    version,
    about = "MCP server for Taiga project management"
)]
struct Cli {
    /// MCP transport to serve.
    #[arg(long, value_enum, default_value_t = Transport::Stdio)]
    transport: Transport,
    /// Address to bind when using the HTTP transport.
    #[arg(long, default_value = "127.0.0.1:8080")]
    bind: String,
    /// Comma-separated hosts accepted in the `Host` header (HTTP transport).
    #[arg(long, env = "TAIGA_HTTP_ALLOWED_HOSTS", value_delimiter = ',')]
    allowed_hosts: Vec<String>,
    /// Maximum JSON-RPC request body size in bytes (HTTP transport).
    #[arg(long, env = "TAIGA_HTTP_MAX_BODY_BYTES", default_value_t = 8 * 1024 * 1024)]
    max_body_bytes: usize,
    /// Log filter (tracing EnvFilter syntax), written to stderr.
    #[arg(long, env = "TAIGA_LOG_LEVEL", default_value = "info")]
    log_level: String,
}

fn init_tracing(level: &str) {
    let filter = tracing_subscriber::EnvFilter::try_new(level)
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    let _ = tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .try_init();
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    init_tracing(&cli.log_level);

    let config = match Config::from_env() {
        Ok(config) => config,
        Err(error) => {
            eprintln!("taiga-mcp: {error}");
            std::process::exit(2);
        }
    };

    tracing::info!(
        base_url = %config.base_url,
        toolset = ?config.toolset,
        read_only = config.read_only,
        "starting taiga-mcp"
    );

    let server = TaigaServer::new(config)?;
    match cli.transport {
        Transport::Stdio => {
            let service = server.serve(stdio()).await?;
            service.waiting().await?;
        }
        Transport::Http => {
            let bind: SocketAddr = cli
                .bind
                .parse()
                .map_err(|error| anyhow::anyhow!("invalid --bind '{}': {error}", cli.bind))?;
            let allowed_hosts = if cli.allowed_hosts.is_empty() {
                http::default_allowed_hosts(&bind)
            } else {
                cli.allowed_hosts
            };
            http::serve_http(server, bind, allowed_hosts, cli.max_body_bytes).await?;
        }
    }
    Ok(())
}
