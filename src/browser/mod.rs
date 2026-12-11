//! Browser backend abstraction — agents never depend on Stub/CDP/Servo details.

mod cdp;
mod firefox;
mod session_backend;
mod stub;

pub use cdp::{CdpBackend, CdpConfig};
pub use firefox::{FirefoxBbackend, FirefoxConfig};
pub use session_backend::SessionBackend;
pub use stub::StubBackend;

use crate::error::{KovaxError, Result};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum BackendKind {
    #[default]
    Stub,
    Cdp,
    Firefox,
    Servo,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TabInfo {
    pub id: String,
    pub url: String,
    pub title: String,
    pub active: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct A11yNode {
    pub ref_id: String,
    pub role: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
    pub children: Vec<A11yNode>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Snapshot {
    pub url: String,
    pub title: String,
    pub tree: A11yNode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NavigateResult {
    pub url: String,
    pub title: String,
    pub status: u16,
}

/// A serializable cookie for persistence.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PersistedCookie {
    pub name: String,
    pub value: String,
    pub domain: String,
    pub path: String,
    #[serde(default)]
    pub secure: bool,
    #[serde(default)]
    pub http_only: bool,
    /// Expiration as Unix timestamp. None = session cookie.
    #[serde(default)]
    pub expires: Option<f64>,
}

#[async_trait]
pub trait BrowserBackend: Send + Sync {
    fn kind(&self) -> BackendKind;

    async fn navigate(&self, tab_id: &str, url: &str) -> Result<NavigateResult>;

    async fn snapshot(&self, tab_id: &str) -> Result<Snapshot>;

    async fn markdown(&self, tab_id: &str) -> Result<String>;

    async fn click(&self, tab_id: &str, ref_id: &str) -> Result<()>;

    async fn fill(&self, tab_id: &str, ref_id: &str, text: &str) -> Result<()>;

    async fn create_tab(&self, url: Option<&str>) -> Result<TabInfo>;

    /// Create a tab in an isolated browser context (separate cookies/cache).
    /// Default implementation falls back to create_tab for backends without
    /// context isolation support.
    async fn create_tab_in_context(&self, _context_id: &str, url: Option<&str>) -> Result<TabInfo> {
        self.create_tab(url).await
    }

    /// Create a new isolated browser context. Returns an opaque context ID.
    /// Default implementation returns an error for backends without context
    /// isolation support.
    async fn create_browser_context(&self) -> Result<String> {
        Err(KovaxError::Backend(
            "browser context isolation not supported by this backend".into(),
        ))
    }

    /// Dispose a browser context and all its tabs.
    /// Default implementation is a no-op for backends without context support.
    async fn dispose_browser_context(&self, _context_id: &str) -> Result<()> {
        Ok(())
    }

    async fn close_tab(&self, tab_id: &str) -> Result<()>;

    async fn list_tabs(&self) -> Result<Vec<TabInfo>>;

    async fn focus_tab(&self, tab_id: &str) -> Result<TabInfo>;

    /// Capture a PNG screenshot of the tab. Returns raw bytes.
    async fn screenshot(&self, tab_id: &str) -> Result<Vec<u8>>;

    /// Shut down this backend and release all resources.
    ///
    /// For session-isolated backends this disposes the browser context.
    /// For the shared CDP/Firefox backend this is a no-op (the process
    /// is shared). Stub is a no-op.
    async fn shutdown(&self) -> Result<()> {
        Ok(())
    }

    /// Whether this backend can serve traffic.
    ///
    /// `/health` only means the process is up. `/ready` calls this.
    /// Stub has nothing to lose. CDP fails when the browser handler has stopped.
    async fn health(&self) -> Result<()> {
        Ok(())
    }

    /// Get all cookies for the current page.
    async fn get_cookies(&self, tab_id: &str) -> Result<Vec<PersistedCookie>>;

    /// Set cookies on the current page.
    async fn set_cookies(&self, tab_id: &str, cookies: &[PersistedCookie]) -> Result<()>;

    /// Clear all cookies.
    async fn clear_cookies(&self, tab_id: &str) -> Result<()>;

    /// Execute JavaScript in the page context and return the result as JSON.
    async fn evaluate_js(&self, tab_id: &str, script: &str) -> Result<serde_json::Value>;
}

pub fn format_a11y_tree(node: &A11yNode, depth: usize) -> String {
    let indent = "  ".repeat(depth);
    let mut line = format!(
        "{indent}- {role} {name:?} [ref={ref_id}]",
        role = node.role,
        name = node.name,
        ref_id = node.ref_id
    );
    if let Some(value) = &node.value {
        line.push_str(&format!(" value={value:?}"));
    }
    let mut out = line;
    for child in &node.children {
        out.push('\n');
        out.push_str(&format_a11y_tree(child, depth + 1));
    }
    out
}
