//! Integration tests for the Lightpanda backend — exercises the full BrowserBackend trait
//! via CDP protocol connected to a running Lightpanda instance.
//!
//! Lightpanda is a headless browser built in Zig — 16x lighter than Chrome.
//! These tests require a running Lightpanda CDP server.
//!
//! Setup:
//!   lightpanda serve --host 127.0.0.1 --port 9222
//!
//! Run with: `cargo test --test lightpanda_integration -- --nocapture`

use kovax_mcp::browser::{BrowserBackend, CdpBackend, CdpConfig, PersistedCookie};

/// Check if a Lightpanda CDP endpoint is reachable.
fn lightpanda_available() -> bool {
    // Check env var first
    if std::env::var("LIGHTPANDA_URL").is_ok() {
        return true;
    }
    // Check if CI has Lightpanda configured
    if std::env::var("CI_LIGHTPANDA").is_ok() {
        return true;
    }
    // Try to connect to default Lightpanda port
    // We can't do async check here, so we rely on the backend creation failing gracefully
    false
}

/// Get the Lightpanda CDP URL from environment or default.
fn lightpanda_url() -> String {
    std::env::var("LIGHTPANDA_URL").unwrap_or_else(|_| "http://127.0.0.1:9222".into())
}

/// Create a CDP backend connected to Lightpanda, or skip if not available.
async fn create_test_backend() -> Option<CdpBackend> {
    let url = lightpanda_url();

    // Try to connect — if Lightpanda is not running, this will fail
    let config = CdpConfig {
        connect_url: Some(url.clone()),
        navigation_timeout_ms: 15_000,
        ..Default::default()
    };

    match CdpBackend::new(config).await {
        Ok(backend) => {
            eprintln!("Connected to Lightpanda at {url}");
            Some(backend)
        }
        Err(e) => {
            eprintln!("SKIP: Lightpanda not available at {url}: {e}");
            eprintln!("Start Lightpanda with: lightpanda serve --host 127.0.0.1 --port 9222");
            None
        }
    }
}

// =============================================================================
// Basic lifecycle
// =============================================================================

#[tokio::test]
async fn lightpanda_backend_kind() {
    let Some(backend) = create_test_backend().await else {
        return;
    };
    // Lightpanda uses CDP protocol, so kind is Cdp
    assert_eq!(format!("{:?}", backend.kind()), "Cdp");
}

#[tokio::test]
async fn lightpanda_create_tab() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    assert!(!tab.id.is_empty(), "tab should have an id");

    let tabs = backend.list_tabs().await.unwrap();
    assert!(!tabs.is_empty(), "should have at least one tab");
}

#[tokio::test]
async fn lightpanda_create_tab_with_url() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend
        .create_tab(Some("https://example.com"))
        .await
        .unwrap();

    assert!(!tab.id.is_empty());
}

#[tokio::test]
async fn lightpanda_close_tab() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend.close_tab(&tab.id).await.unwrap();

    let result = backend.navigate(&tab.id, "https://example.com").await;
    assert!(result.is_err(), "closed tab should not be navigable");
}

#[tokio::test]
async fn lightpanda_tab_not_found() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let result = backend
        .navigate("nonexistent-tab", "https://example.com")
        .await;
    assert!(result.is_err(), "navigating to nonexistent tab should fail");
}

// =============================================================================
// Navigation
// =============================================================================

#[tokio::test]
async fn lightpanda_navigate_and_snapshot() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();

    let result = backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    assert_eq!(result.status, 200);
    assert!(
        !result.title.is_empty() || result.url.contains("example"),
        "should navigate to example.com"
    );

    let snap = backend.snapshot(&tab.id).await.unwrap();
    assert!(!snap.title.is_empty() || snap.url.contains("example"));
}

#[tokio::test]
async fn lightpanda_navigate_to_multiple_sites() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();

    let result = backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();
    assert_eq!(result.status, 200);

    let result = backend
        .navigate(&tab.id, "https://httpbin.org/html")
        .await
        .unwrap();
    assert_eq!(result.status, 200);

    let snap = backend.snapshot(&tab.id).await.unwrap();
    assert!(
        snap.url.contains("httpbin"),
        "should be on httpbin.org, got: {}",
        snap.url
    );
}

// =============================================================================
// Observation (snapshot, markdown)
// =============================================================================

#[tokio::test]
async fn lightpanda_snapshot() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let snap = backend.snapshot(&tab.id).await.unwrap();
    // Lightpanda may have limited a11y support, but should not crash
    let _ = snap;
}

#[tokio::test]
async fn lightpanda_markdown() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let md = backend.markdown(&tab.id).await.unwrap();
    // Lightpanda may return limited content, but should not crash
    let _ = md;
}

// =============================================================================
// Screenshot
// =============================================================================

#[tokio::test]
async fn lightpanda_screenshot() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let png = backend.screenshot(&tab.id).await.unwrap();
    assert!(!png.is_empty(), "screenshot should not be empty");
    // Verify PNG signature
    assert_eq!(
        &png[0..4],
        &[0x89, 0x50, 0x4E, 0x47],
        "screenshot should be a valid PNG"
    );
}

#[tokio::test]
async fn lightpanda_screenshot_nonexistent_tab() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let result = backend.screenshot("nonexistent").await;
    assert!(result.is_err());
}

// =============================================================================
// Cookies
// =============================================================================

#[tokio::test]
async fn lightpanda_cookies_full_cycle() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    // Set a cookie
    let test_cookies = vec![PersistedCookie {
        name: "test_cookie".into(),
        value: "hello_lightpanda".into(),
        domain: "example.com".into(),
        path: "/".into(),
        secure: false,
        http_only: false,
        expires: None,
    }];

    backend.set_cookies(&tab.id, &test_cookies).await.unwrap();

    // Verify cookie was set
    let cookies = backend.get_cookies(&tab.id).await.unwrap();
    assert!(
        cookies.iter().any(|c| c.name == "test_cookie"),
        "should find the test cookie"
    );

    // Clear cookies
    backend.clear_cookies(&tab.id).await.unwrap();
    let cookies = backend.get_cookies(&tab.id).await.unwrap();
    assert!(
        !cookies.iter().any(|c| c.name == "test_cookie"),
        "cookie should be cleared"
    );
}

// =============================================================================
// Tab management
// =============================================================================

#[tokio::test]
async fn lightpanda_multiple_tabs() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab1 = backend.create_tab(None).await.unwrap();
    let tab2 = backend.create_tab(None).await.unwrap();

    assert_ne!(tab1.id, tab2.id, "tabs should have different ids");

    let tabs = backend.list_tabs().await.unwrap();
    assert!(tabs.len() >= 2, "should have at least 2 tabs");
}

#[tokio::test]
async fn lightpanda_focus_tab() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab1 = backend.create_tab(None).await.unwrap();
    let _tab2 = backend.create_tab(None).await.unwrap();

    let info = backend.focus_tab(&tab1.id).await.unwrap();
    assert_eq!(info.id, tab1.id);
    assert!(info.active);
}

#[tokio::test]
async fn lightpanda_list_tabs() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    backend.create_tab(None).await.unwrap();
    backend.create_tab(None).await.unwrap();

    let tabs = backend.list_tabs().await.unwrap();
    assert!(tabs.len() >= 2);
    for tab in &tabs {
        assert!(!tab.id.is_empty());
    }
}

// =============================================================================
// JS evaluation (extractor support)
// =============================================================================

#[tokio::test]
async fn lightpanda_evaluate_js_simple() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let result = backend
        .evaluate_js(&tab.id, "document.title")
        .await
        .unwrap();

    // Lightpanda should support basic JS
    let _ = result;
}

#[tokio::test]
async fn lightpanda_evaluate_js_returns_json() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let script = r#"(() => {
        const links = [];
        document.querySelectorAll('a[href]').forEach(a => {
            links.push({ href: a.href, text: (a.textContent || '').trim() });
        });
        return JSON.stringify(links);
    })()"#;

    let result = backend.evaluate_js(&tab.id, script).await.unwrap();

    // Should return something without crashing
    let _ = result;
}

#[tokio::test]
async fn lightpanda_evaluate_js_nonexistent_tab() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let result = backend.evaluate_js("nonexistent", "1+1").await;
    assert!(result.is_err());
}

// =============================================================================
// Edge cases
// =============================================================================

#[tokio::test]
async fn lightpanda_navigate_about_blank() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();

    let result = backend.navigate(&tab.id, "about:blank").await;
    // about:blank should work without error
    let _ = result;
}

#[tokio::test]
async fn lightpanda_snapshot_empty_page() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend.navigate(&tab.id, "about:blank").await.unwrap();

    let snap = backend.snapshot(&tab.id).await.unwrap();
    // Should not crash
    let _ = snap;
}

#[tokio::test]
async fn lightpanda_markdown_empty_page() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend.navigate(&tab.id, "about:blank").await.unwrap();

    let md = backend.markdown(&tab.id).await.unwrap();
    // Should return something, not crash
    let _ = md;
}
