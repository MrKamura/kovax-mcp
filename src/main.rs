use anyhow::Result;
use kovax_mcp::{AppConfig, CookieStore, KovaxServer};
use rmcp::{
    transport::{
        stdio,
        streamable_http_server::{
            session::local::LocalSessionManager, StreamableHttpServerConfig, StreamableHttpService,
        },
    },
    ServiceExt,
};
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

    let cookies_dir = config.resolve_cookies_dir();
    let cookie_store = CookieStore::new(&cookies_dir);
    if cookie_store.enabled() {
        tracing::info!("cookie persistence enabled: {cookies_dir}");
    }

    let server = match backend_kind.as_str() {
        "cdp" => {
            tracing::info!("using CDP backend (real Chromium)");
            let cdp_config = config.to_cdp_config();
            KovaxServer::with_cdp_and_cookies(policy, cdp_config, cookie_store).await?
        }
        _ => {
            tracing::info!("using stub backend");
            KovaxServer::new(policy)
        }
    };

    let transport_kind = config.resolve_transport_kind();

    match transport_kind.as_str() {
        "http" => {
            let port = config.resolve_port();
            let bind = config.resolve_bind();
            tracing::info!("transport: streamable HTTP on {bind}:{port}");

            let ct = tokio_util::sync::CancellationToken::new();
            let server_clone = server.clone();

            let service = StreamableHttpService::new(
                move || Ok(server_clone.clone()),
                LocalSessionManager::default().into(),
                StreamableHttpServerConfig::default().with_cancellation_token(ct.child_token()),
            );

            let router = axum::Router::new().route_service("/mcp", service);
            let listener = tokio::net::TcpListener::bind(format!("{bind}:{port}")).await?;

            axum::serve(listener, router)
                .with_graceful_shutdown(async move {
                    tokio::signal::ctrl_c().await.ok();
                    ct.cancel();
                })
                .await?;
        }
        _ => {
            tracing::info!("transport: stdio");
            let service = server.serve(stdio()).await.inspect_err(|err| {
                tracing::error!("failed to serve MCP: {err:?}");
            })?;
            service.waiting().await?;
        }
    }

    Ok(())
}
