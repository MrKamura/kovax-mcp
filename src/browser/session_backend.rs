//! Session-isolated browser backend.
//!
//! Wraps a shared CDP/Firefox process with a per-session browser context,
//! so each session gets isolated cookies, cache, and localStorage — the same
//! boundary Playwright and Puppeteer enforce via `browser.newContext()`.
//!
//! The wrapper also enforces a *tab boundary*: it tracks which tab IDs belong
//! to this session and rejects operations on any other tab. Without this, the
//! shared `CdpBackend.pages` map would let one session's `list_tabs`,
//! `tab_focus`, or `snapshot` reach into another session's context.

use super::{BackendKind, BrowserBackend, NavigateResult, PersistedCookie, Snapshot, TabInfo};
use crate::error::{KovaxError, Result};
use async_trait::async_trait;
use std::collections::HashSet;
use std::sync::Arc;
use tokio::sync::Mutex;

/// A session-isolated browser backend backed by a shared browser process.
///
/// Each `SessionBackend` owns one browser context (CDP) or user context
/// (Firefox). All tabs created through it live in that context, and the
/// wrapper refuses to operate on tabs it did not create.
pub struct SessionBackend {
    /// The shared browser process (Chrome or Firefox).
    inner: Arc<dyn BrowserBackend>,
    /// Opaque context ID returned by `inner.create_browser_context()`.
    context_id: String,
    /// Tab IDs that belong to this session. Operations on any other tab id
    /// are rejected, enforcing the session boundary on the shared pages map.
    owned_tabs: Mutex<HashSet<String>>,
}

impl SessionBackend {
    /// Create a new session-isolated backend.
    ///
    /// Creates a browser context in the shared process and returns a backend
    /// that operates exclusively within that context.
    pub async fn new(inner: Arc<dyn BrowserBackend>) -> Result<Self> {
        let context_id = inner.create_browser_context().await?;
        Ok(Self {
            inner,
            context_id,
            owned_tabs: Mutex::new(HashSet::new()),
        })
    }

    /// The context ID for this session.
    pub fn context_id(&self) -> &str {
        &self.context_id
    }

    /// Check that a tab id belongs to this session. Returns an error if not.
    async fn require_owned(&self, tab_id: &str) -> Result<()> {
        let owned = self.owned_tabs.lock().await;
        if owned.contains(tab_id) {
            Ok(())
        } else {
            Err(KovaxError::TabNotFound(tab_id.into()))
        }
    }
}

#[async_trait]
impl BrowserBackend for SessionBackend {
    fn kind(&self) -> BackendKind {
        self.inner.kind()
    }

    async fn navigate(&self, tab_id: &str, url: &str) -> Result<NavigateResult> {
        self.require_owned(tab_id).await?;
        self.inner.navigate(tab_id, url).await
    }

    async fn snapshot(&self, tab_id: &str) -> Result<Snapshot> {
        self.require_owned(tab_id).await?;
        self.inner.snapshot(tab_id).await
    }

    async fn markdown(&self, tab_id: &str) -> Result<String> {
        self.require_owned(tab_id).await?;
        self.inner.markdown(tab_id).await
    }

    async fn click(&self, tab_id: &str, ref_id: &str) -> Result<()> {
        self.require_owned(tab_id).await?;
        self.inner.click(tab_id, ref_id).await
    }

    async fn fill(&self, tab_id: &str, ref_id: &str, text: &str) -> Result<()> {
        self.require_owned(tab_id).await?;
        self.inner.fill(tab_id, ref_id, text).await
    }

    async fn create_tab(&self, url: Option<&str>) -> Result<TabInfo> {
        // All tabs are created in this session's isolated context.
        let tab = self
            .inner
            .create_tab_in_context(&self.context_id, url)
            .await?;
        self.owned_tabs.lock().await.insert(tab.id.clone());
        Ok(tab)
    }

    async fn create_tab_in_context(&self, _context_id: &str, url: Option<&str>) -> Result<TabInfo> {
        // SessionBackend is already scoped to one context; ignore the argument.
        let tab = self
            .inner
            .create_tab_in_context(&self.context_id, url)
            .await?;
        self.owned_tabs.lock().await.insert(tab.id.clone());
        Ok(tab)
    }

    async fn close_tab(&self, tab_id: &str) -> Result<()> {
        self.require_owned(tab_id).await?;
        self.owned_tabs.lock().await.remove(tab_id);
        self.inner.close_tab(tab_id).await
    }

    async fn list_tabs(&self) -> Result<Vec<TabInfo>> {
        // Only return tabs that belong to this session, never the shared map's
        // other-session tabs.
        let owned = self.owned_tabs.lock().await;
        let all = self.inner.list_tabs().await?;
        Ok(all.into_iter().filter(|t| owned.contains(&t.id)).collect())
    }

    async fn focus_tab(&self, tab_id: &str) -> Result<TabInfo> {
        self.require_owned(tab_id).await?;
        self.inner.focus_tab(tab_id).await
    }

    async fn screenshot(&self, tab_id: &str) -> Result<Vec<u8>> {
        self.require_owned(tab_id).await?;
        self.inner.screenshot(tab_id).await
    }

    async fn get_cookies(&self, tab_id: &str) -> Result<Vec<PersistedCookie>> {
        self.require_owned(tab_id).await?;
        self.inner.get_cookies(tab_id).await
    }

    async fn set_cookies(&self, tab_id: &str, cookies: &[PersistedCookie]) -> Result<()> {
        self.require_owned(tab_id).await?;
        self.inner.set_cookies(tab_id, cookies).await
    }

    async fn clear_cookies(&self, tab_id: &str) -> Result<()> {
        self.require_owned(tab_id).await?;
        self.inner.clear_cookies(tab_id).await
    }

    async fn evaluate_js(&self, tab_id: &str, script: &str) -> Result<serde_json::Value> {
        self.require_owned(tab_id).await?;
        self.inner.evaluate_js(tab_id, script).await
    }

    async fn shutdown(&self) -> Result<()> {
        self.inner.dispose_browser_context(&self.context_id).await
    }
}

impl Drop for SessionBackend {
    fn drop(&mut self) {
        // Best-effort cleanup: dispose the browser context.
        // We can't await in Drop, so spawn a task.
        let inner = self.inner.clone();
        let ctx_id = self.context_id.clone();
        tokio::spawn(async move {
            if let Err(e) = inner.dispose_browser_context(&ctx_id).await {
                tracing::warn!("failed to dispose browser context {ctx_id}: {e}");
            }
        });
    }
}
