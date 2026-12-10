use clap::{Parser, ValueEnum};
use rmcp::ServiceExt;
use rmcp::transport::stdio;

use taiga_mcp::{Config, TaigaServer};

#[derive(Debug, Clone, Copy, ValueEnum)]
enum Transport {
    /// Newline-delimited JSON-RPC over stdin/stdout.
    Stdio,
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
    }
    Ok(())
}
