use anyhow::Result;
use kovax_mcp::{KovaxServer, PolicyConfig};
use rmcp::{ServiceExt, transport::stdio};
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
    let server = KovaxServer::new(policy);

    let service = server.serve(stdio()).await.inspect_err(|err| {
        tracing::error!("failed to serve MCP: {err:?}");
    })?;

    service.waiting().await?;
    Ok(())
}
