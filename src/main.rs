mod proxy;
mod config;
mod router;

use anyhow::Result;
use clap::Parser;
use tracing::{info, error};
use tracing_subscriber::EnvFilter;

use config::Config;
use proxy::ProxyServer;

/// Lightweight async HTTP/1.1 reverse proxy
#[derive(Parser, Debug)]
#[command(name = "rust-http-proxy", version, about)]
struct Args {
    /// Address to listen on
    #[arg(short, long, default_value = "127.0.0.1:8080")]
    listen: String,

    /// Upstream target (e.g. http://127.0.0.1:3000)
    #[arg(short, long, default_value = "http://127.0.0.1:3000")]
    target: String,

    /// Log level (trace, debug, info, warn, error)
    #[arg(long, default_value = "info")]
    log_level: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // Init structured logging
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new(&args.log_level)),
        )
        .init();

    let config = Config {
        listen_addr: args.listen.clone(),
        upstream_addr: args.target.clone(),
    };

    info!(
        listen = %config.listen_addr,
        upstream = %config.upstream_addr,
        "Starting rust-http-proxy"
    );

    let server = ProxyServer::new(config);

    if let Err(e) = server.run().await {
        error!("Proxy server error: {}", e);
        std::process::exit(1);
    }

    Ok(())
}
