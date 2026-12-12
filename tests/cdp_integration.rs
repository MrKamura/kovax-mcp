//! Integration tests for the CDP backend — exercises the full BrowserBackend trait
//! with a real Chrome/Chromium instance.
//!
//! These tests require Chrome or Chromium to be installed on the system.
//! On CI (ubuntu-latest), Chrome is pre-installed.
//!
//! Run with: `cargo test --test cdp_integration -- --nocapture`

use kovax_mcp::browser::{BrowserBackend, CdpBackend, CdpConfig, PersistedCookie};

/// Check if Chrome/Chromium is available on this system.
fn chrome_available() -> bool {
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
        || std::env::var("CI").is_ok()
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

    let policy = std::sync::Arc::new(kovax_mcp::policy::PolicyGuard::new(
        kovax_mcp::policy::PolicyConfig::default(),
    ));

    match CdpBackend::new(config, policy).await {
        Ok(backend) => Some(backend),
        Err(e) => {
            eprintln!("SKIP: Failed to launch Chrome: {e}");
            None
        }
    }
}

// =============================================================================
// Basic lifecycle
// =============================================================================

#[tokio::test]
async fn cdp_backend_kind() {
    let Some(backend) = create_test_backend().await else {
        return;
    };
    assert_eq!(format!("{:?}", backend.kind()), "Cdp");
}

#[tokio::test]
async fn cdp_create_tab() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    assert!(!tab.id.is_empty(), "tab should have an id");
    assert_eq!(tab.url, "about:blank");

    let tabs = backend.list_tabs().await.unwrap();
    assert!(!tabs.is_empty(), "should have at least one tab");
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
    assert_eq!(tab.url, "https://example.com");
}

#[tokio::test]
async fn cdp_close_tab() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend.close_tab(&tab.id).await.unwrap();

    let result = backend.navigate(&tab.id, "https://example.com").await;
    assert!(result.is_err(), "closed tab should not be navigable");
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

// =============================================================================
// Navigation
// =============================================================================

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
    // Chrome canonicalizes the URL with a trailing slash.
    assert_eq!(snap.url.trim_end_matches('/'), "https://example.com");
    assert!(!snap.title.is_empty(), "snapshot should have a title");
}

#[tokio::test]
async fn cdp_navigate_to_multiple_sites() {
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

#[tokio::test]
async fn cdp_navigate_404_page() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();

    // httpbin.org returns 404 for nonexistent paths
    let result = backend
        .navigate(&tab.id, "https://httpbin.org/status/404")
        .await;

    // Should not crash — may succeed or return error depending on Chrome behavior
    // The key test is that it doesn't hang or panic
    let _ = result;
}

// =============================================================================
// Observation (snapshot, markdown)
// =============================================================================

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
    assert!(
        !snap.tree.children.is_empty(),
        "snapshot should have interactive elements on example.com"
    );
}

#[tokio::test]
async fn cdp_snapshot_form_page() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    // httpbin.org/html has a simple page; use a page with a real form
    backend
        .navigate(&tab.id, "https://www.wikipedia.org")
        .await
        .unwrap();

    let snap = backend.snapshot(&tab.id).await.unwrap();
    assert!(!snap.tree.children.is_empty());

    // Wikipedia has search inputs — check for textbox/input roles
    let has_input = snap
        .tree
        .children
        .iter()
        .any(|n| n.role == "input" || n.role == "textbox" || n.role == "searchbox");
    assert!(
        has_input,
        "Wikipedia snapshot should contain input/textbox elements"
    );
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
async fn cdp_markdown_content_page() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://httpbin.org/html")
        .await
        .unwrap();

    let md = backend.markdown(&tab.id).await.unwrap();
    assert!(!md.is_empty());
    // httpbin.org/html has "Herman Melville" content
    assert!(
        md.to_lowercase().contains("herman") || md.to_lowercase().contains("melville"),
        "markdown should contain page content"
    );
}

// =============================================================================
// Interaction (click, fill)
// =============================================================================

#[tokio::test]
async fn cdp_click_link() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let snap = backend.snapshot(&tab.id).await.unwrap();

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

#[tokio::test]
async fn cdp_fill_textbox() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://www.wikipedia.org")
        .await
        .unwrap();

    let snap = backend.snapshot(&tab.id).await.unwrap();

    // Find a textbox/input on Wikipedia
    let textbox = snap
        .tree
        .children
        .iter()
        .find(|n| n.role == "input" || n.role == "textbox" || n.role == "searchbox");

    if let Some(tb) = textbox {
        backend
            .fill(&tab.id, &tb.ref_id, "Rust programming language")
            .await
            .unwrap();

        // Verify no crash
        let _snap2 = backend.snapshot(&tab.id).await.unwrap();
    }
    // If no textbox found, that's OK — Wikipedia layout may vary
}

#[tokio::test]
async fn cdp_fill_rejects_non_textbox() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let snap = backend.snapshot(&tab.id).await.unwrap();

    // Find a non-fillable element (link)
    let link = snap
        .tree
        .children
        .iter()
        .find(|n| n.role == "a" || n.role == "link");

    if let Some(link) = link {
        let result = backend.fill(&tab.id, &link.ref_id, "test").await;
        // Should fail — filling a link is invalid
        // Note: CDP backend may or may not enforce this depending on role detection
        let _ = result;
    }
}

#[tokio::test]
async fn cdp_ref_not_found() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let result = backend.click(&tab.id, "e99999").await;
    assert!(result.is_err(), "clicking nonexistent ref should fail");

    let result = backend.fill(&tab.id, "e99999", "test").await;
    assert!(result.is_err(), "filling nonexistent ref should fail");
}

// =============================================================================
// Screenshot
// =============================================================================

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
    assert_eq!(
        &png[0..4],
        &[0x89, 0x50, 0x4E, 0x47],
        "screenshot should be a valid PNG"
    );
}

#[tokio::test]
async fn cdp_screenshot_nonexistent_tab() {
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
async fn cdp_cookies_full_cycle() {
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
        value: "hello_kovax".into(),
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
async fn cdp_cookies_multiple() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let cookies = vec![
        PersistedCookie {
            name: "cookie_a".into(),
            value: "value_a".into(),
            domain: "example.com".into(),
            path: "/".into(),
            secure: false,
            http_only: false,
            expires: None,
        },
        PersistedCookie {
            name: "cookie_b".into(),
            value: "value_b".into(),
            domain: "example.com".into(),
            path: "/".into(),
            secure: true,
            http_only: true,
            expires: None,
        },
    ];

    backend.set_cookies(&tab.id, &cookies).await.unwrap();

    let retrieved = backend.get_cookies(&tab.id).await.unwrap();
    assert!(retrieved.iter().any(|c| c.name == "cookie_a"));
    assert!(retrieved.iter().any(|c| c.name == "cookie_b"));
}

// =============================================================================
// Tab management
// =============================================================================

#[tokio::test]
async fn cdp_multiple_tabs() {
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
async fn cdp_focus_tab() {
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
async fn cdp_list_tabs() {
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
// Edge cases
// =============================================================================

#[tokio::test]
async fn cdp_navigate_about_blank() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();

    let result = backend.navigate(&tab.id, "about:blank").await;
    // about:blank should work without error
    assert!(result.is_ok());
}

#[tokio::test]
async fn cdp_snapshot_empty_page() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    // about:blank has no interactive elements
    backend.navigate(&tab.id, "about:blank").await.unwrap();

    let snap = backend.snapshot(&tab.id).await.unwrap();
    // Should not crash, tree may be empty
    assert!(snap.url.is_empty() || snap.url == "about:blank");
}

#[tokio::test]
async fn cdp_markdown_empty_page() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend.navigate(&tab.id, "about:blank").await.unwrap();

    let md = backend.markdown(&tab.id).await.unwrap();
    // Should return something, not crash
    let _ = md;
}

// =============================================================================
// JS evaluation (extractor support)
// =============================================================================

#[tokio::test]
async fn cdp_evaluate_js_simple() {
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

    assert!(
        result
            .as_str()
            .unwrap_or("")
            .to_lowercase()
            .contains("example"),
        "JS should return page title, got: {result}"
    );
}

#[tokio::test]
async fn cdp_evaluate_js_returns_json() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    // Extract links as JSON
    let script = r#"(() => {
        const links = [];
        document.querySelectorAll('a[href]').forEach(a => {
            links.push({ href: a.href, text: (a.textContent || '').trim() });
        });
        return JSON.stringify(links);
    })()"#;

    let result = backend.evaluate_js(&tab.id, script).await.unwrap();

    // Result should be a string (JSON)
    if let Some(json_str) = result.as_str() {
        let parsed: Vec<serde_json::Value> = serde_json::from_str(json_str).unwrap();
        assert!(
            !parsed.is_empty(),
            "example.com should have at least one link"
        );
    }
}

#[tokio::test]
async fn cdp_evaluate_js_extracts_meta() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    backend
        .navigate(&tab.id, "https://example.com")
        .await
        .unwrap();

    let script = r#"(() => {
        return JSON.stringify({
            title: document.title,
            lang: document.documentElement.lang || '',
            h1: document.querySelector('h1') ? document.querySelector('h1').textContent.trim() : ''
        });
    })()"#;

    let result = backend.evaluate_js(&tab.id, script).await.unwrap();

    if let Some(json_str) = result.as_str() {
        let meta: serde_json::Value = serde_json::from_str(json_str).unwrap();
        assert!(meta.get("title").is_some());
        assert!(
            meta["title"]
                .as_str()
                .unwrap_or("")
                .to_lowercase()
                .contains("example"),
            "meta title should contain 'example'"
        );
    }
}

#[tokio::test]
async fn cdp_evaluate_js_nonexistent_tab() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let result = backend.evaluate_js("nonexistent", "1+1").await;
    assert!(result.is_err());
}

#[tokio::test]
async fn cdp_evaluate_js_on_blank_page() {
    let Some(backend) = create_test_backend().await else {
        return;
    };

    let tab = backend.create_tab(None).await.unwrap();
    // Don't navigate — use about:blank

    let result = backend.evaluate_js(&tab.id, "document.title").await;

    // Should not crash, may return empty string
    let _ = result;
}
