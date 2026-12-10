//! Integration tests for SessionStore — exercises session lifecycle
//! with the stub backend.

use kovax_mcp::browser::StubBackend;
use kovax_mcp::policy::{PolicyConfig, PolicyGuard};
use kovax_mcp::session::SessionStore;
use std::sync::Arc;

fn make_store() -> SessionStore {
    let policy = Arc::new(PolicyGuard::new(PolicyConfig::default()));
    let factory: Arc<dyn Fn() -> Arc<dyn kovax_mcp::browser::BrowserBackend> + Send + Sync> =
        Arc::new(|| Arc::new(StubBackend::new()));
    SessionStore::new(policy, factory)
}

#[tokio::test]
async fn session_create_and_list() {
    let store = make_store();
    let info = store.create(Some("test".into())).await.unwrap();
    assert!(!info.id.is_empty());
    assert_eq!(info.label.as_deref(), Some("test"));
    assert_eq!(info.tab_count, 1);

    let list = store.list().await.unwrap();
    assert_eq!(list.len(), 1);
}

#[tokio::test]
async fn session_close() {
    let store = make_store();
    let info = store.create(None).await.unwrap();
    store.close(&info.id).await.unwrap();

    let list = store.list().await.unwrap();
    assert!(list.is_empty());
}

#[tokio::test]
async fn session_close_nonexistent() {
    let store = make_store();
    let result = store.close("nonexistent").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn session_max_limit() {
    let policy = Arc::new(PolicyGuard::new(PolicyConfig {
        max_sessions: 2,
        ..Default::default()
    }));
    let factory: Arc<dyn Fn() -> Arc<dyn kovax_mcp::browser::BrowserBackend> + Send + Sync> =
        Arc::new(|| Arc::new(StubBackend::new()));
    let store = SessionStore::new(policy, factory);

    store.create(None).await.unwrap();
    store.create(None).await.unwrap();
    let result = store.create(None).await;
    assert!(result.is_err(), "should reject 3rd session");
}

#[tokio::test]
async fn session_require_active_tab() {
    let store = make_store();
    let info = store.create(None).await.unwrap();

    let (_backend, tab_id) = store.require_active_tab(&info.id).await.unwrap();
    assert!(!tab_id.is_empty());
}

#[tokio::test]
async fn session_ensure_default() {
    let store = make_store();

    // First call creates
    let id1 = store.ensure_default_session().await.unwrap();
    let id2 = store.ensure_default_session().await.unwrap();
    assert_eq!(id1, id2, "should return same default session");
}

#[tokio::test]
async fn session_backend_access() {
    let store = make_store();
    let info = store.create(None).await.unwrap();

    let backend = store.backend(&info.id).await.unwrap();
    assert_eq!(format!("{:?}", backend.kind()), "Stub");
}
