//! Firefox backend — drives real Firefox via WebDriver BiDi protocol.
//!
//! This backend uses the `thirtyfour` crate with BiDi support to control
//! Firefox through the WebDriver BiDi protocol.

use super::{
    A11yNode, BackendKind, BrowserBackend, NavigateResult, PersistedCookie, Snapshot, TabInfo,
};
use crate::error::{KovaxError, Result};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::Arc;
use thirtyfour::prelude::*;
use tokio::sync::Mutex;
use uuid::Uuid;

/// Configuration for the Firefox backend.
#[derive(Debug, Clone)]
pub struct FirefoxConfig {
    /// Firefox executable path (auto-detect if None).
    pub firefox_path: Option<String>,
    /// Launch headless (default true for agent use).
    pub headless: bool,
    /// Navigation timeout in milliseconds (default 30s).
    pub navigation_timeout_ms: u64,
    /// Proxy server URL (e.g. "http://proxy:8080" or "socks5://proxy:1080").
    pub proxy: Option<String>,
}

impl Default for FirefoxConfig {
    fn default() -> Self {
        Self {
            firefox_path: None,
            headless: true,
            navigation_timeout_ms: 30_000,
            proxy: None,
        }
    }
}

/// Simplified accessibility element for ref tracking.
#[derive(Debug, Clone)]
struct A11yElement {
    role: String,
    name: String,
    value: Option<String>,
}

/// Firefox backend — one Firefox instance shared across all sessions.
pub struct FirefoxBbackend {
    driver: Arc<Mutex<Option<WebDriver>>>,
    pages: Mutex<HashMap<String, PageHandle>>,
    navigation_timeout_ms: u64,
}

/// A page handle wrapping a WebDriver WebElement with our metadata.
struct PageHandle {
    element_id: String,
    url: String,
    title: String,
    nodes: HashMap<String, A11yElement>,
}

impl FirefoxBbackend {
    /// Create a new Firefox backend.
    pub async fn new(config: FirefoxConfig) -> Result<Self> {
        let mut caps = DesiredCapabilities::firefox();

        if config.headless {
            caps.add_arg("-headless");
        }

        if let Some(ref path) = config.firefox_path {
            caps.set_firefox_binary(path);
        }

        if let Some(ref proxy) = config.proxy {
            // Firefox proxy configuration via preferences
            let mut prefs =
                thirtyfour::common::capabilities::firefox::FirefoxPreferences::default();
            prefs.set("network.proxy.type".to_string(), serde_json::json!(1)); // Manual proxy

            if proxy.starts_with("socks5://") {
                let addr = proxy.trim_start_matches("socks5://");
                let parts: Vec<&str> = addr.split(':').collect();
                if parts.len() == 2 {
                    prefs.set(
                        "network.proxy.socks".to_string(),
                        serde_json::json!(parts[0]),
                    );
                    prefs.set(
                        "network.proxy.socks_port".to_string(),
                        serde_json::json!(parts[1].parse::<i32>().unwrap_or(1080)),
                    );
                }
            } else if proxy.starts_with("http://") {
                let addr = proxy.trim_start_matches("http://");
                let parts: Vec<&str> = addr.split(':').collect();
                if parts.len() == 2 {
                    prefs.set(
                        "network.proxy.http".to_string(),
                        serde_json::json!(parts[0]),
                    );
                    prefs.set(
                        "network.proxy.http_port".to_string(),
                        serde_json::json!(parts[1].parse::<i32>().unwrap_or(8080)),
                    );
                }
            }

            let _ = caps.set_preferences(prefs);
        }

        // Connect to geckodriver (assumes it's running or will be auto-managed)
        let driver = WebDriver::new("http://localhost:4444", caps)
            .await
            .map_err(|e| KovaxError::Backend(format!("failed to connect to Firefox: {e}")))?;

        let nav_timeout = config.navigation_timeout_ms;

        Ok(Self {
            driver: Arc::new(Mutex::new(Some(driver))),
            pages: Mutex::new(HashMap::new()),
            navigation_timeout_ms: nav_timeout,
        })
    }

    /// Build accessibility elements from the page's DOM via JS.
    async fn build_a11y_elements(driver: &WebDriver) -> Result<HashMap<String, A11yElement>> {
        let mut nodes = HashMap::new();

        let js = r#"
            (() => {
                const elements = [];
                const selectors = 'a, button, input, textarea, select, [role], [onclick], [tabindex]';
                const els = document.querySelectorAll(selectors);

                for (const el of els) {
                    const rect = el.getBoundingClientRect();
                    if (rect.width === 0 || rect.height === 0) continue;

                    const role = el.getAttribute('role') || el.tagName.toLowerCase();
                    const name = el.getAttribute('aria-label') ||
                                 el.getAttribute('placeholder') ||
                                 (el.textContent || '').trim().slice(0, 100) ||
                                 el.getAttribute('title') || '';
                    const value = el.value || el.getAttribute('value') || '';

                    elements.push({ role, name, value });
                }
                return JSON.stringify(elements);
            })()
        "#;

        let result = driver
            .execute(js, [])
            .await
            .map_err(|e| KovaxError::Backend(format!("failed to execute a11y script: {e}")))?;

        if let Some(json_str) = result.value().and_then(|v| v.as_str()) {
            if let Ok(elements) = serde_json::from_str::<Vec<serde_json::Value>>(json_str) {
                for (idx, el) in elements.into_iter().enumerate() {
                    let ref_id = format!("e{}", idx + 1);
                    let role = el
                        .get("role")
                        .and_then(|v| v.as_str())
                        .unwrap_or("generic")
                        .to_string();
                    let name = el
                        .get("name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("")
                        .to_string();
                    let value = el
                        .get("value")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                        .map(|s| s.to_string());

                    nodes.insert(ref_id, A11yElement { role, name, value });
                }
            }
        }

        Ok(nodes)
    }

    /// Build an A11yNode tree from stored elements.
    fn build_tree(&self, elements: &HashMap<String, A11yElement>) -> A11yNode {
        let children: Vec<A11yNode> = elements
            .iter()
            .map(|(ref_id, el)| A11yNode {
                ref_id: ref_id.clone(),
                role: el.role.clone(),
                name: el.name.clone(),
                value: el.value.clone(),
                children: Vec::new(),
            })
            .collect();

        A11yNode {
            ref_id: "root".into(),
            role: "RootWebArea".into(),
            name: "Page".into(),
            value: None,
            children,
        }
    }
}

#[async_trait]
impl BrowserBackend for FirefoxBbackend {
    fn kind(&self) -> BackendKind {
        BackendKind::Firefox
    }

    async fn navigate(&self, tab_id: &str, url: &str) -> Result<NavigateResult> {
        let pages = self.pages.lock().await;
        let _handle = pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let driver_guard = self.driver.lock().await;
        let driver = driver_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("driver not initialized".into()))?;

        let timeout = std::time::Duration::from_millis(self.navigation_timeout_ms);

        // Navigate with timeout
        tokio::time::timeout(timeout, driver.goto(url))
            .await
            .map_err(|_| {
                KovaxError::Navigation(format!(
                    "navigation timed out after {}ms",
                    self.navigation_timeout_ms
                ))
            })?
            .map_err(|e| KovaxError::Navigation(format!("navigation failed: {e}")))?;

        // Get title
        let title = driver
            .title()
            .await
            .map_err(|e| KovaxError::Backend(format!("failed to get title: {e}")))?;

        // Rebuild a11y elements
        let nodes = Self::build_a11y_elements(driver).await?;

        drop(pages);
        let mut pages = self.pages.lock().await;
        if let Some(handle) = pages.get_mut(tab_id) {
            handle.url = url.to_string();
            handle.title = title.clone();
            handle.nodes = nodes;
        }

        Ok(NavigateResult {
            url: url.to_string(),
            title,
            status: 200,
        })
    }

    async fn snapshot(&self, tab_id: &str) -> Result<Snapshot> {
        let pages = self.pages.lock().await;
        let handle = pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let tree = self.build_tree(&handle.nodes);

        Ok(Snapshot {
            url: handle.url.clone(),
            title: handle.title.clone(),
            tree,
        })
    }

    async fn markdown(&self, tab_id: &str) -> Result<String> {
        let pages = self.pages.lock().await;
        let handle = pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let driver_guard = self.driver.lock().await;
        let driver = driver_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("driver not initialized".into()))?;

        let js = r#"
            (() => {
                const title = document.title;
                const url = window.location.href;
                const body = document.body ? document.body.innerText : '';
                return `# ${title}\n\nURL: ${url}\n\n${body}`;
            })()
        "#;

        let result = driver
            .execute(js, [])
            .await
            .map_err(|e| KovaxError::Backend(format!("markdown extraction failed: {e}")))?;

        let text = result
            .value()
            .and_then(|v| v.as_str())
            .unwrap_or("(empty page)");
        Ok(text.to_string())
    }

    async fn click(&self, tab_id: &str, ref_id: &str) -> Result<()> {
        let pages = self.pages.lock().await;
        let handle = pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        if !handle.nodes.contains_key(ref_id) {
            return Err(KovaxError::RefNotFound(ref_id.into()));
        }

        let driver_guard = self.driver.lock().await;
        let driver = driver_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("driver not initialized".into()))?;

        let ref_num: usize = ref_id
            .trim_start_matches('e')
            .parse()
            .map_err(|_| KovaxError::InvalidArgument(format!("invalid ref: {ref_id}")))?;

        let js = format!(
            r#"
            (() => {{
                const selectors = 'a, button, input, textarea, select, [role], [onclick], [tabindex]';
                const els = document.querySelectorAll(selectors);
                let visible = [];
                for (const el of els) {{
                    const rect = el.getBoundingClientRect();
                    if (rect.width > 0 && rect.height > 0) {{
                        visible.push(el);
                    }}
                }}
                if (visible[{idx}]) {{
                    visible[{idx}].click();
                    return 'clicked';
                }}
                return 'not_found';
            }})()
        "#,
            idx = ref_num.saturating_sub(1)
        );

        driver
            .execute(&js, [])
            .await
            .map_err(|e| KovaxError::Backend(format!("click failed: {e}")))?;

        Ok(())
    }

    async fn fill(&self, tab_id: &str, ref_id: &str, text: &str) -> Result<()> {
        let pages = self.pages.lock().await;
        let handle = pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let el = handle
            .nodes
            .get(ref_id)
            .ok_or_else(|| KovaxError::RefNotFound(ref_id.into()))?;

        if el.role != "textbox" && el.role != "searchbox" && el.role != "input" {
            return Err(KovaxError::InvalidArgument(format!(
                "ref `{ref_id}` role `{}` is not fillable",
                el.role
            )));
        }

        let driver_guard = self.driver.lock().await;
        let driver = driver_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("driver not initialized".into()))?;

        let ref_num: usize = ref_id
            .trim_start_matches('e')
            .parse()
            .map_err(|_| KovaxError::InvalidArgument(format!("invalid ref: {ref_id}")))?;

        let text_json = serde_json::to_string(text).unwrap_or_else(|_| "\"\"".into());

        let js = format!(
            r#"
            (() => {{
                const selectors = 'input[type="text"], input[type="search"], input:not([type]), textarea, [contenteditable]';
                const els = document.querySelectorAll(selectors);
                let visible = [];
                for (const el of els) {{
                    const rect = el.getBoundingClientRect();
                    if (rect.width > 0 && rect.height > 0) {{
                        visible.push(el);
                    }}
                }}
                if (visible[{idx}]) {{
                    visible[{idx}].value = {text};
                    visible[{idx}].dispatchEvent(new Event('input', {{ bubbles: true }}));
                    visible[{idx}].dispatchEvent(new Event('change', {{ bubbles: true }}));
                    return 'filled';
                }}
                return 'not_found';
            }})()
        "#,
            idx = ref_num.saturating_sub(1),
            text = text_json
        );

        driver
            .execute(&js, [])
            .await
            .map_err(|e| KovaxError::Backend(format!("fill failed: {e}")))?;

        Ok(())
    }

    async fn create_tab(&self, url: Option<&str>) -> Result<TabInfo> {
        let driver_guard = self.driver.lock().await;
        let driver = driver_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("driver not initialized".into()))?;

        let initial_url = url.unwrap_or("about:blank");

        // Create new window (tab)
        driver
            .new_window()
            .await
            .map_err(|e| KovaxError::Backend(format!("failed to create tab: {e}")))?;

        if initial_url != "about:blank" {
            driver
                .goto(initial_url)
                .await
                .map_err(|e| KovaxError::Backend(format!("failed to navigate: {e}")))?;
        }

        let id = Uuid::new_v4().to_string();
        let title = driver
            .title()
            .await
            .map_err(|e| KovaxError::Backend(format!("failed to get title: {e}")))?;

        let nodes = Self::build_a11y_elements(driver).await?;

        let mut pages = self.pages.lock().await;
        pages.insert(
            id.clone(),
            PageHandle {
                element_id: id.clone(),
                url: initial_url.to_string(),
                title: title.clone(),
                nodes,
            },
        );

        Ok(TabInfo {
            id,
            url: initial_url.to_string(),
            title,
            active: true,
        })
    }

    async fn close_tab(&self, tab_id: &str) -> Result<()> {
        let mut pages = self.pages.lock().await;
        if pages.remove(tab_id).is_none() {
            return Err(KovaxError::TabNotFound(tab_id.into()));
        }
        Ok(())
    }

    async fn list_tabs(&self) -> Result<Vec<TabInfo>> {
        let pages = self.pages.lock().await;
        Ok(pages
            .iter()
            .map(|(id, h)| TabInfo {
                id: id.clone(),
                url: h.url.clone(),
                title: h.title.clone(),
                active: true,
            })
            .collect())
    }

    async fn focus_tab(&self, tab_id: &str) -> Result<TabInfo> {
        let pages = self.pages.lock().await;
        let handle = pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        Ok(TabInfo {
            id: tab_id.to_string(),
            url: handle.url.clone(),
            title: handle.title.clone(),
            active: true,
        })
    }

    async fn screenshot(&self, tab_id: &str) -> Result<Vec<u8>> {
        let _pages = self.pages.lock().await;
        let _handle = _pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let driver_guard = self.driver.lock().await;
        let driver = driver_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("driver not initialized".into()))?;

        // Save to temp file and read back
        let temp_path =
            std::env::temp_dir().join(format!("kovax-screenshot-{}.png", uuid::Uuid::new_v4()));
        driver
            .screenshot(&temp_path)
            .await
            .map_err(|e| KovaxError::Backend(format!("screenshot failed: {e}")))?;

        let screenshot = std::fs::read(&temp_path)
            .map_err(|e| KovaxError::Backend(format!("failed to read screenshot: {e}")))?;

        // Clean up temp file
        let _ = std::fs::remove_file(&temp_path);

        Ok(screenshot)
    }

    async fn get_cookies(&self, tab_id: &str) -> Result<Vec<PersistedCookie>> {
        let _pages = self.pages.lock().await;
        let _handle = _pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let driver_guard = self.driver.lock().await;
        let driver = driver_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("driver not initialized".into()))?;

        let cookies = driver
            .get_all_cookies()
            .await
            .map_err(|e| KovaxError::Backend(format!("get_cookies failed: {e}")))?;

        Ok(cookies
            .into_iter()
            .map(|c| PersistedCookie {
                name: c.name().to_string(),
                value: c.value().to_string(),
                domain: c.domain().to_string(),
                path: c.path().to_string(),
                secure: c.secure(),
                http_only: c.http_only(),
                expires: c.expiry().and_then(|e| {
                    // Convert NaiveDateTime to Unix timestamp
                    let epoch = chrono::DateTime::from_timestamp(0, 0)
                        .map(|dt| dt.naive_utc())
                        .unwrap_or_default();
                    let duration = e.signed_duration_since(epoch);
                    Some(duration.num_milliseconds() as f64 / 1000.0)
                }),
            })
            .collect())
    }

    async fn set_cookies(&self, tab_id: &str, cookies: &[PersistedCookie]) -> Result<()> {
        let _pages = self.pages.lock().await;
        let _handle = _pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let driver_guard = self.driver.lock().await;
        let driver = driver_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("driver not initialized".into()))?;

        for cookie in cookies {
            let mut builder = thirtyfour::prelude::CookieBuilder::new(&cookie.name, &cookie.value)
                .domain(&cookie.domain)
                .path(&cookie.path);

            if cookie.secure {
                builder = builder.secure();
            }
            if cookie.http_only {
                builder = builder.http_only();
            }
            if let Some(expiry) = cookie.expires {
                // Convert Unix timestamp to NaiveDateTime
                let expiry_time = chrono::DateTime::from_timestamp(expiry as i64, 0)
                    .map(|dt| dt.naive_utc())
                    .unwrap_or_else(|| chrono::DateTime::from_timestamp(0, 0).unwrap().naive_utc());
                builder = builder.expiry(expiry_time);
            }

            driver
                .add_cookie(builder.build())
                .await
                .map_err(|e| KovaxError::Backend(format!("set_cookie failed: {e}")))?;
        }

        Ok(())
    }

    async fn clear_cookies(&self, tab_id: &str) -> Result<()> {
        let _pages = self.pages.lock().await;
        let _handle = _pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let driver_guard = self.driver.lock().await;
        let driver = driver_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("driver not initialized".into()))?;

        driver
            .delete_all_cookies()
            .await
            .map_err(|e| KovaxError::Backend(format!("clear_cookies failed: {e}")))?;

        Ok(())
    }
}
