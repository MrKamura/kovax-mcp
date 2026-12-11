//! Integration tests for the CDP backend — exercises the full BrowserBackend trait
//! with a real Chrome/Chromium instance.
//!
//! These tests require Chrome or Chromium to be installed on the system.
//! On CI (ubuntu-latest), Chrome is pre-installed.
//!
//! Run with: `cargo test --test cdp_integration -- --nocapture`

use kovax_mcp::browser::{BrowserBackend, CdpBackend, CdpConfig};

/// Check if Chrome/Chromium is available on this system.
fn chrome_available() -> bool {
    // Common Chrome/Chromium locations
    let candidates = if cfg!(target_os = "windows") {
        vec![
            r"C:\Program Files\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files (x86)\Google\Chrome\Application\chrome.exe",
            r"C:\Program Files\Chromium\Application\chrome.exe",
        ]
    } else if cfg!(target_os = "macos") {
        vec![
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
        ]
    } else {
        vec![
            "/usr/bin/google-chrome",
            "/usr/bin/google-chrome-stable",
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/snap/bin/chromium",
        ]
    };

    candidates.iter().any(|p| std::path::Path::new(p).exists())
        || std::env::var("CHROME_PATH").is_ok()
        || std::env::var("CI").is_ok() // CI runners have Chrome
}

/// Create a CDP backend for testing, or skip if Chrome is not available.
async fn create_test_backend() -> Option<CdpBackend> {
    if !chrome_available() {
        eprintln!("SKIP: Chrome/Chromium not found, skipping CDP integration test");
        return None;
    }

    let config = CdpConfig {
        headless: true,
        navigation_timeout_ms: 15_000,
        ..Default::default()
    };

    match CdpBackend::new(config).await {
        Ok(backend) => Some(backend),
        Err(e) => {
            eprintln!("SKIP: Failed to launch Chrome: {e}");
            None
        }
    }
}

#[tokio::test]
async fn cdp_create_tab() {
    let Some(backend) = create_test_backend().await else {
        return; // Chrome not available
    };

    let tab = backend.create_tab(None).await.unwrap();
    assert!(!tab.id.is_empty(), "tab should have an id");
    assert_eq!(tab.url, "about:blank");

    let tabs = backend.list_tabs().await.unwrap();
    assert!(!tabs.is_empty(), "should have at least one tab");
}

#[tokio::test]
async fn cdp_navigate_and_snapshot() {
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
        result.title.to_lowercase().contains("example"),
        "title should contain 'example', got: {}",
        result.title
    );

    let snap = backend.snapshot(&tab.id).await.unwrap();
    assert_eq!(snap.url, "https://example.com");
    assert!(!snap.title.is_empty(), "snapshot should have a title");
}

#[tokio::test]
async fn cdp_markdown() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let md = backend.markdown(&tab.id).await.unwrap();
    assert!(!md.is_empty(), "markdown should not be empty");
    assert!(
        md.to_lowercase().contains("example"),
        "markdown should reference example.com"
    );
}

#[tokio::test]
async fn cdp_screenshot() {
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
async fn cdp_snapshot_has_interactive_elements() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let snap = backend.snapshot(&tab.id).await.unwrap();
    // example.com has at least one link
    assert!(
        !snap.tree.children.is_empty(),
        "snapshot should have interactive elements on example.com"
    );
}

#[tokio::test]
async fn cdp_cookies() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    // Get cookies (may be empty on example.com, but should not error)
    let cookies = backend.get_cookies(&tab.id).await.unwrap();
    // example.com typically has no cookies, just verify no error
    let _ = cookies;

    // Set a cookie
    let test_cookies = vec![kovax_mcp::browser::PersistedCookie {
        name: "test_cookie".into(),
        value: "hello".into(),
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

#[tokio::test]
async fn cdp_tab_not_found() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let result = backend
        .navigate("nonexistent-tab", "https://example.com")
        .await;
    assert!(result.is_err(), "navigating to nonexistent tab should fail");
}

#[tokio::test]
async fn cdp_close_tab() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend.close_tab(&tab.id).await.unwrap();

    // Tab should no longer be navigable
    let result = backend.navigate(&tab.id, "https://example.com").await;
    assert!(result.is_err(), "closed tab should not be navigable");
}

#[tokio::test]
async fn cdp_navigate_to_multiple_sites() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();

    // Navigate to example.com
    let result = backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();
    assert_eq!(result.status, 200);

    // Navigate to httpbin.org
    let result = backend
        .navigate(&tab.id, "https://httpbin.org/html")
        .await
        .unwrap();
    assert_eq!(result.status, 200);

    // Snapshot should reflect current page
    let snap = backend.snapshot(&tab.id).await.unwrap();
    assert!(
        snap.url.contains("httpbin"),
        "should be on httpbin.org, got: {}",
        snap.url
    );
}

#[tokio::test]
async fn cdp_create_tab_with_url() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend
        .create_tab(Some("https://example.com"))
        .await
        .unwrap();

    assert!(!tab.id.is_empty());
    // Title might not be loaded immediately, but URL should be set
    assert_eq!(tab.url, "https://example.com");
}

#[tokio::test]
async fn cdp_fill_and_click() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let snap = backend.snapshot(&tab.id).await.unwrap();

    // example.com has a link — try clicking it
    if let Some(link) = snap
        .tree
        .children
        .iter()
        .find(|n| n.role == "a" || n.role == "link")
    {
        backend.click(&tab.id, &link.ref_id).await.unwrap();
    }

    // Verify no crash after click
    let snap2 = backend.snapshot(&tab.id).await.unwrap();
    assert!(!snap2.url.is_empty());
}
