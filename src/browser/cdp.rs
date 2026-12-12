//! CDP backend — drives real Chromium/Lightpanda via Chrome DevTools Protocol.
//!
//! This backend launches a real Chrome/Chromium instance and controls it
//! via the Chrome DevTools Protocol using the `chromiumoxide` crate.

use super::{
    A11yNode, BackendKind, BrowserBackend, NavigateResult, PersistedCookie, Snapshot, TabInfo,
};
use crate::error::{KovaxError, Result};
use async_trait::async_trait;
use chromiumoxide::browser::{Browser, BrowserConfig};
use chromiumoxide::cdp::browser_protocol::browser::BrowserContextId;
use chromiumoxide::cdp::browser_protocol::page::CaptureScreenshotFormat;
use chromiumoxide::cdp::browser_protocol::target::{
    CreateBrowserContextParams, CreateTargetParams,
};
use chromiumoxide::cdp::js_protocol::runtime::EvaluateParams;
use chromiumoxide::page::{Page, ScreenshotParams};
use futures::StreamExt;
use std::collections::HashMap;

use std::sync::Arc;
use tokio::sync::{oneshot, Mutex};
use uuid::Uuid;

/// Strip leading dashes. chromiumoxide renders every switch as `--{key}`.
fn chrome_switch(raw: &str) -> String {
    raw.trim().trim_start_matches('-').to_string()
}

/// Configuration for the CDP backend.
#[derive(Debug, Clone)]
pub struct CdpConfig {
    /// Chrome executable path (auto-detect if None).
    pub chrome_path: Option<String>,
    /// Launch headless (default true for agent use).
    pub headless: bool,
    /// Additional Chrome args.
    pub args: Vec<String>,
    /// Navigation timeout in milliseconds (default 30s).
    pub navigation_timeout_ms: u64,
    /// Proxy server URL (e.g. "http://proxy:8080" or "socks5://proxy:1080").
    pub proxy: Option<String>,
    /// Bypass proxy for these hosts (comma-separated patterns).
    pub proxy_bypass: Option<String>,
    /// Connect to an existing CDP endpoint instead of launching Chrome.
    /// Use this for Lightpanda: `Some("http://127.0.0.1:9222")`.
    /// When set, chrome_path/headless/args/proxy are ignored.
    pub connect_url: Option<String>,
}

impl Default for CdpConfig {
    fn default() -> Self {
        Self {
            chrome_path: None,
            headless: true,
            args: vec![
                "--no-sandbox".into(),
                "--disable-dev-shm-usage".into(),
                "--disable-gpu".into(),
            ],
            navigation_timeout_ms: 30_000,
            proxy: None,
            proxy_bypass: None,
            connect_url: None,
        }
    }
}

/// A page handle wrapping a chromiumoxide Page with our metadata.
struct PageHandle {
    page: Page,
    url: String,
    title: String,
    nodes: HashMap<String, A11yElement>,
}

/// Simplified accessibility element for ref tracking.
#[derive(Debug, Clone)]
struct A11yElement {
    role: String,
    name: String,
    value: Option<String>,
}

/// CDP backend — one Chrome process shared across all sessions.
pub struct CdpBackend {
    browser: Arc<Mutex<Option<Browser>>>,
    handler_task: Option<tokio::task::JoinHandle<()>>,
    shutdown_tx: Option<oneshot::Sender<()>>,
    pages: Mutex<HashMap<String, PageHandle>>,
    navigation_timeout_ms: u64,
    policy: Arc<crate::policy::PolicyGuard>,
}

impl CdpBackend {
    /// Create a new CDP backend.
    ///
    /// If `config.connect_url` is set, connects to an existing CDP endpoint
    /// (e.g. Lightpanda at `http://127.0.0.1:9222`).
    /// Otherwise launches a new Chrome/Chromium instance.
    pub async fn new(config: CdpConfig, policy: Arc<crate::policy::PolicyGuard>) -> Result<Self> {
        let (browser, mut handler) = if let Some(ref url) = config.connect_url {
            // Connect to existing CDP endpoint (Lightpanda, remote Chrome, etc.)
            tracing::info!("connecting to existing CDP endpoint: {url}");
            Browser::connect(url).await.map_err(|e| {
                KovaxError::Backend(format!("failed to connect to CDP at {url}: {e}"))
            })?
        } else {
            // Launch a new Chrome/Chromium instance
            let mut builder = BrowserConfig::builder();

            if let Some(ref path) = config.chrome_path {
                builder = builder.chrome_executable(path.as_str());
            }

            // Note: chromiumoxide defaults to headless. Call with_head() for headed mode.
            if !config.headless {
                builder = builder.with_head();
            }

            // chromiumoxide prefixes `--` itself. Config flags already include
            // the dashes, so passing them through verbatim becomes `----no-sandbox`
            // and Chrome keeps the sandbox on.
            for arg in &config.args {
                let switch = chrome_switch(arg);
                if switch == "no-sandbox" || switch == "disable-setuid-sandbox" {
                    builder = builder.no_sandbox();
                }
                if !switch.is_empty() {
                    builder = builder.arg(switch);
                }
            }

            // Proxy support: --proxy-server and --proxy-bypass-list
            if let Some(ref proxy) = config.proxy {
                tracing::info!("using proxy: {proxy}");
                builder = builder.arg(chrome_switch(&format!("--proxy-server={proxy}")));
            }
            if let Some(ref bypass) = config.proxy_bypass {
                builder = builder.arg(chrome_switch(&format!("--proxy-bypass-list={bypass}")));
            }

            let browser_config = builder
                .build()
                .map_err(|e| KovaxError::Backend(format!("failed to build browser config: {e}")))?;

            Browser::launch(browser_config)
                .await
                .map_err(|e| KovaxError::Backend(format!("failed to launch browser: {e}")))?
        };

        let (shutdown_tx, mut shutdown_rx) = oneshot::channel::<()>();

        let handler_task = tokio::spawn(async move {
            loop {
                tokio::select! {
                    _ = &mut shutdown_rx => {
                        tracing::info!("CDP handler shutting down");
                        break;
                    }
                    event = handler.next() => {
                        if event.is_none() {
                            tracing::warn!("CDP handler stream ended");
                            break;
                        }
                    }
                }
            }
        });

        let nav_timeout = config.navigation_timeout_ms;

        Ok(Self {
            browser: Arc::new(Mutex::new(Some(browser))),
            handler_task: Some(handler_task),
            shutdown_tx: Some(shutdown_tx),
            pages: Mutex::new(HashMap::new()),
            navigation_timeout_ms: nav_timeout,
            policy,
        })
    }

    /// Extract title from a page.
    async fn get_title(page: &Page) -> String {
        page.get_title().await.ok().flatten().unwrap_or_default()
    }

    /// Build accessibility elements from the page's DOM via JS.
    async fn build_a11y_elements(page: &Page) -> HashMap<String, A11yElement> {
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

        let eval_params = match EvaluateParams::builder()
            .expression(js)
            .return_by_value(true)
            .build()
        {
            Ok(p) => p,
            Err(_) => return nodes,
        };

        if let Ok(result) = page.evaluate(eval_params).await {
            // result.value() returns Option<&serde_json::Value>
            if let Some(val) = result.value() {
                if let Some(json_str) = val.as_str() {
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
            }
        }

        nodes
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
impl BrowserBackend for CdpBackend {
    fn kind(&self) -> BackendKind {
        BackendKind::Cdp
    }

    async fn navigate(&self, tab_id: &str, url: &str) -> Result<NavigateResult> {
        let mut pages = self.pages.lock().await;
        let handle = pages
            .get_mut(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let page = &handle.page;
        let timeout = std::time::Duration::from_millis(self.navigation_timeout_ms);

        // Navigate with timeout
        tokio::time::timeout(timeout, page.goto(url))
            .await
            .map_err(|_| {
                KovaxError::Navigation(format!(
                    "navigation timed out after {}ms",
                    self.navigation_timeout_ms
                ))
            })?
            .map_err(|e| KovaxError::Navigation(format!("navigation failed: {e}")))?;

        // Wait for load with timeout
        tokio::time::timeout(timeout, page.wait_for_navigation())
            .await
            .map_err(|_| {
                KovaxError::Navigation(format!(
                    "navigation wait timed out after {}ms",
                    self.navigation_timeout_ms
                ))
            })?
            .map_err(|e| KovaxError::Navigation(format!("navigation wait failed: {e}")))?;

        // Capture the FINAL url after any redirects. Chrome follows redirects
        // transparently, so the requested url may differ from where we landed.
        let final_url = page
            .url()
            .await
            .ok()
            .flatten()
            .unwrap_or_else(|| url.to_string());

        // Re-check the final URL against policy: a public page can redirect to
        // a private/loopback host, and only the post-navigation URL reveals it.
        // about:blank never goes through DNS; it is always allowed.
        if final_url != "about:blank" {
            if let Err(err) = self.policy.check_navigation_resolved(&final_url).await {
                // Best-effort: navigate the tab away from the blocked target.
                let _ = page.goto("about:blank").await;
                handle.url = "about:blank".to_string();
                return Err(err);
            }
        }

        // Get title
        let title = Self::get_title(page).await;

        // Rebuild a11y elements
        let nodes = Self::build_a11y_elements(page).await;

        handle.url = final_url.clone();
        handle.title = title.clone();
        handle.nodes = nodes;

        Ok(NavigateResult {
            url: final_url,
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

        let page = &handle.page;

        let js = r#"
            (() => {
                const title = document.title;
                const url = window.location.href;
                const body = document.body ? document.body.innerText : '';
                return `# ${title}\n\nURL: ${url}\n\n${body}`;
            })()
        "#;

        let eval_params = EvaluateParams::builder()
            .expression(js)
            .return_by_value(true)
            .build()
            .map_err(|e| KovaxError::Backend(format!("failed to build evaluate params: {e}")))?;

        let result = page
            .evaluate(eval_params)
            .await
            .map_err(|e| KovaxError::Backend(format!("markdown extraction failed: {e}")))?;

        // result.value() returns Option<&serde_json::Value>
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

        let page = &handle.page;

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

        let eval_params = EvaluateParams::builder()
            .expression(js)
            .return_by_value(true)
            .build()
            .map_err(|e| KovaxError::Backend(format!("failed to build evaluate params: {e}")))?;

        let _ = page.evaluate(eval_params).await;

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

        let page = &handle.page;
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

        let eval_params = EvaluateParams::builder()
            .expression(js)
            .return_by_value(true)
            .build()
            .map_err(|e| KovaxError::Backend(format!("failed to build evaluate params: {e}")))?;

        let _ = page.evaluate(eval_params).await;

        Ok(())
    }

    async fn create_tab(&self, url: Option<&str>) -> Result<TabInfo> {
        let browser_guard = self.browser.lock().await;
        let browser = browser_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("browser not initialized".into()))?;

        let initial_url = url.unwrap_or("about:blank");

        let page = browser
            .new_page(initial_url)
            .await
            .map_err(|e| KovaxError::Backend(format!("failed to create page: {e}")))?;

        let id = Uuid::new_v4().to_string();
        let title = Self::get_title(&page).await;
        let nodes = Self::build_a11y_elements(&page).await;

        let mut pages = self.pages.lock().await;
        pages.insert(
            id.clone(),
            PageHandle {
                page,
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
        let pages = self.pages.lock().await;
        let handle = pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let params = ScreenshotParams::builder()
            .format(CaptureScreenshotFormat::Png)
            .build();

        handle
            .page
            .screenshot(params)
            .await
            .map_err(|e| KovaxError::Backend(format!("screenshot failed: {e}")))
    }

    async fn get_cookies(&self, tab_id: &str) -> Result<Vec<PersistedCookie>> {
        let pages = self.pages.lock().await;
        let handle = pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let cookies = handle
            .page
            .get_cookies()
            .await
            .map_err(|e| KovaxError::Backend(format!("get_cookies failed: {e}")))?;

        Ok(cookies
            .into_iter()
            .map(|c| PersistedCookie {
                name: c.name,
                value: c.value,
                domain: c.domain,
                path: c.path,
                secure: c.secure,
                http_only: c.http_only,
                // CDP uses -1 for session cookies; convert to None
                expires: if c.expires >= 0.0 {
                    Some(c.expires)
                } else {
                    None
                },
            })
            .collect())
    }

    async fn set_cookies(&self, tab_id: &str, cookies: &[PersistedCookie]) -> Result<()> {
        let pages = self.pages.lock().await;
        let handle = pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let params: Vec<chromiumoxide::cdp::browser_protocol::network::CookieParam> = cookies
            .iter()
            .map(|c| {
                let mut p = chromiumoxide::cdp::browser_protocol::network::CookieParam::new(
                    c.name.clone(),
                    c.value.clone(),
                );
                if !c.domain.is_empty() {
                    p.domain = Some(c.domain.clone());
                }
                p.path = Some(c.path.clone());
                p.secure = Some(c.secure);
                p.http_only = Some(c.http_only);
                p
            })
            .collect();

        handle
            .page
            .set_cookies(params)
            .await
            .map_err(|e| KovaxError::Backend(format!("set_cookies failed: {e}")))?;

        Ok(())
    }

    async fn clear_cookies(&self, tab_id: &str) -> Result<()> {
        let pages = self.pages.lock().await;
        let handle = pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        // Get all cookies, then delete them one by one
        let cookies = handle
            .page
            .get_cookies()
            .await
            .map_err(|e| KovaxError::Backend(format!("clear_cookies: get failed: {e}")))?;

        let delete_params: Vec<_> = cookies
            .iter()
            .map(|c| {
                let mut param = chromiumoxide::cdp::browser_protocol::network::CookieParam::new(
                    c.name.clone(),
                    c.value.clone(),
                );
                param.domain = Some(c.domain.clone());
                param.path = Some(c.path.clone());
                chromiumoxide::cdp::browser_protocol::network::DeleteCookiesParams::from_cookie(
                    &param,
                )
            })
            .collect();

        if !delete_params.is_empty() {
            handle
                .page
                .delete_cookies(delete_params)
                .await
                .map_err(|e| KovaxError::Backend(format!("clear_cookies: delete failed: {e}")))?;
        }

        Ok(())
    }

    async fn evaluate_js(&self, tab_id: &str, script: &str) -> Result<serde_json::Value> {
        let pages = self.pages.lock().await;
        let handle = pages
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let eval_params = EvaluateParams::builder()
            .expression(script)
            .return_by_value(true)
            .build()
            .map_err(|e| KovaxError::Backend(format!("failed to build evaluate params: {e}")))?;

        let result = handle
            .page
            .evaluate(eval_params)
            .await
            .map_err(|e| KovaxError::Backend(format!("JS evaluation failed: {e}")))?;

        match result.value() {
            Some(val) => Ok(val.clone()),
            None => Ok(serde_json::Value::Null),
        }
    }

    async fn create_browser_context(&self) -> Result<String> {
        let browser_guard = self.browser.lock().await;
        let browser = browser_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("browser not initialized".into()))?;

        let context_id = browser
            .create_browser_context(CreateBrowserContextParams::default())
            .await
            .map_err(|e| KovaxError::Backend(format!("failed to create browser context: {e}")))?;

        Ok(context_id.inner().clone())
    }

    async fn create_tab_in_context(&self, context_id: &str, url: Option<&str>) -> Result<TabInfo> {
        let browser_guard = self.browser.lock().await;
        let browser = browser_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("browser not initialized".into()))?;

        let initial_url = url.unwrap_or("about:blank");

        // Reconstruct BrowserContextId from the stored string
        let ctx_id = BrowserContextId::new(context_id);

        let params = CreateTargetParams {
            url: initial_url.to_string(),
            browser_context_id: Some(ctx_id),
            ..Default::default()
        };

        let page = browser
            .new_page(params)
            .await
            .map_err(|e| KovaxError::Backend(format!("failed to create page in context: {e}")))?;

        let id = Uuid::new_v4().to_string();
        let title = Self::get_title(&page).await;
        let nodes = Self::build_a11y_elements(&page).await;

        let mut pages = self.pages.lock().await;
        pages.insert(
            id.clone(),
            PageHandle {
                page,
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

    async fn dispose_browser_context(&self, context_id: &str) -> Result<()> {
        let browser_guard = self.browser.lock().await;
        let browser = browser_guard
            .as_ref()
            .ok_or_else(|| KovaxError::Backend("browser not initialized".into()))?;

        let ctx_id = BrowserContextId::new(context_id);

        browser
            .dispose_browser_context(ctx_id)
            .await
            .map_err(|e| KovaxError::Backend(format!("failed to dispose browser context: {e}")))?;

        Ok(())
    }

    async fn health(&self) -> Result<()> {
        if self
            .handler_task
            .as_ref()
            .is_some_and(|task| task.is_finished())
        {
            return Err(KovaxError::Backend("browser handler has stopped".into()));
        }
        let browser = self.browser.lock().await;
        if browser.is_none() {
            return Err(KovaxError::Backend("browser is not running".into()));
        }
        Ok(())
    }
}

impl Drop for CdpBackend {
    fn drop(&mut self) {
        // Signal the handler task to shut down gracefully.
        if let Some(tx) = self.shutdown_tx.take() {
            let _ = tx.send(());
        }
        // Give the task a moment, then abort if still running.
        if let Some(handle) = self.handler_task.take() {
            handle.abort();
        }
    }
}
