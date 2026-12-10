use anyhow::Result;
use kovax_mcp::{KovaxServer, PolicyConfig};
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

    let policy = PolicyConfig::default();

    // Backend selection: set KOVAX_BACKEND=cdp to use real Chromium,
    // or leave unset / KOVAX_BACKEND=stub for the in-memory stub.
    let backend_kind = std::env::var("KOVAX_BACKEND")
        .unwrap_or_else(|_| "stub".into())
        .to_lowercase();

    let server = match backend_kind.as_str() {
        "cdp" => {
            tracing::info!("using CDP backend (real Chromium)");
            KovaxServer::with_cdp(policy).await?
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
