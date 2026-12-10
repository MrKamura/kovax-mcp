//! Integration tests for the stub backend — exercises the full BrowserBackend trait
//! without requiring a real Chrome installation.

use kovax_mcp::browser::{BrowserBackend, StubBackend};

#[tokio::test]
async fn stub_create_and_list_tabs() {
    let backend = StubBackend::new();
    let tab = backend.create_tab(None).await.unwrap();
    assert!(!tab.id.is_empty());
    assert_eq!(tab.url, "about:blank");

    let tabs = backend.list_tabs().await.unwrap();
    assert_eq!(tabs.len(), 1);
    assert_eq!(tabs[0].id, tab.id);
}

#[tokio::test]
async fn stub_navigate_and_snapshot() {
    let backend = StubBackend::new();
    let tab = backend.create_tab(None).await.unwrap();

    let result = backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();
    assert_eq!(result.status, 200);
    assert!(result.title.contains("example.com"));

    let snap = backend.snapshot(&tab.id).await.unwrap();
    assert_eq!(snap.url, "https://example.com");
    assert!(!snap.tree.children.is_empty(), "should have a11y nodes");
}

#[tokio::test]
async fn stub_markdown() {
    let backend = StubBackend::new();
    let tab = backend.create_tab(None).await.unwrap();
    backend.navigate(&tab.id, "https://test.org").await.unwrap();

    let md = backend.markdown(&tab.id).await.unwrap();
    assert!(md.contains("test.org"));
    assert!(md.contains("stub"));
}

#[tokio::test]
async fn stub_click_and_fill() {
    let backend = StubBackend::new();
    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let snap = backend.snapshot(&tab.id).await.unwrap();

    // Find a textbox ref
    let textbox_ref = snap
        .tree
        .children
        .iter()
        .find(|n| n.role == "textbox")
        .expect("stub should have a textbox");

    // Fill it
    backend
        .fill(&tab.id, &textbox_ref.ref_id, "hello world")
        .await
        .unwrap();

    // Click a button
    let button_ref = snap
        .tree
        .children
        .iter()
        .find(|n| n.role == "button")
        .expect("stub should have a button");

    backend.click(&tab.id, &button_ref.ref_id).await.unwrap();
}

#[tokio::test]
async fn stub_fill_rejects_non_textbox() {
    let backend = StubBackend::new();
    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let snap = backend.snapshot(&tab.id).await.unwrap();
    let button_ref = snap
        .tree
        .children
        .iter()
        .find(|n| n.role == "button")
        .unwrap();

    let result = backend.fill(&tab.id, &button_ref.ref_id, "test").await;
    assert!(result.is_err(), "filling a button should fail");
}

#[tokio::test]
async fn stub_ref_not_found() {
    let backend = StubBackend::new();
    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let result = backend.click(&tab.id, "e9999").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn stub_tab_not_found() {
    let backend = StubBackend::new();
    let result = backend.navigate("nonexistent", "https://example.com").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn stub_close_tab() {
    let backend = StubBackend::new();
    let tab = backend.create_tab(None).await.unwrap();
    backend.close_tab(&tab.id).await.unwrap();

    let tabs = backend.list_tabs().await.unwrap();
    assert!(tabs.is_empty());
}

#[tokio::test]
async fn stub_screenshot() {
    let backend = StubBackend::new();
    let tab = backend.create_tab(None).await.unwrap();

    let png = backend.screenshot(&tab.id).await.unwrap();
    assert!(!png.is_empty());
    // Verify PNG signature
    assert_eq!(&png[0..4], &[0x89, 0x50, 0x4E, 0x47]);
}

#[tokio::test]
async fn stub_focus_tab() {
    let backend = StubBackend::new();
    let tab1 = backend.create_tab(None).await.unwrap();
    let _tab2 = backend.create_tab(None).await.unwrap();

    let info = backend.focus_tab(&tab1.id).await.unwrap();
    assert_eq!(info.id, tab1.id);
    assert!(info.active);
}

#[tokio::test]
async fn stub_create_tab_with_url() {
    let backend = StubBackend::new();
    let tab = backend
        .create_tab(Some("https://example.com"))
        .await
        .unwrap();
    assert_eq!(tab.url, "https://example.com");
    assert!(tab.title.contains("example.com"));
}
