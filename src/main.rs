use anyhow::Result;
use kovax_mcp::{AppConfig, KovaxServer};
use rmcp::{transport::stdio, ServiceExt};
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<()> {
    // MCP hosts speak on stdout — keep logs on stderr only.
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env().add_directive(tracing::Level::INFO.into()))
        .with_writer(std::io::stderr)
        .with_ansi(false)
        .init();

    tracing::info!("starting kovax-mcp {}", env!("CARGO_PKG_VERSION"));

    // Load config: KOVAX_CONFIG env → config/default.toml → built-in defaults.
    let config = AppConfig::load();
    let policy = config.to_policy_config();
    let backend_kind = config.resolve_backend_kind();

    tracing::info!("backend kind: {backend_kind}");

    let server = match backend_kind.as_str() {
        "cdp" => {
            tracing::info!("using CDP backend (real Chromium)");
            let cdp_config = config.to_cdp_config();
            KovaxServer::with_cdp_config(policy, cdp_config).await?
        }
        _ => {
            tracing::info!("using stub backend");
            KovaxServer::new(policy)
        }
    };

    let service = server.serve(stdio()).await.inspect_err(|err| {
        tracing::error!("failed to serve MCP: {err:?}");
    })?;

    service.waiting().await?;
    Ok(())
}
