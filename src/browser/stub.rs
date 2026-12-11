//! In-memory stub backend for development and tests (no real browser).

use super::{
    A11yNode, BackendKind, BrowserBackend, NavigateResult, PersistedCookie, Snapshot, TabInfo,
};
use crate::error::{KovaxError, Result};
use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use tokio::sync::Mutex;
use uuid::Uuid;

#[derive(Debug)]
struct StubTab {
    id: String,
    url: String,
    title: String,
    body: String,
    nodes: HashMap<String, StubElement>,
}

#[derive(Debug, Clone)]
struct StubElement {
    role: String,
    name: String,
    value: Option<String>,
}

pub struct StubBackend {
    tabs: Mutex<HashMap<String, StubTab>>,
    order: Mutex<Vec<String>>,
    active: Mutex<Option<String>>,
    ref_seq: AtomicU64,
}

impl StubBackend {
    pub fn new() -> Self {
        Self {
            tabs: Mutex::new(HashMap::new()),
            order: Mutex::new(Vec::new()),
            active: Mutex::new(None),
            ref_seq: AtomicU64::new(1),
        }
    }

    fn next_ref(&self) -> String {
        let n = self.ref_seq.fetch_add(1, Ordering::Relaxed);
        format!("e{n}")
    }

    fn synthesize_page(url: &str) -> (String, String, Vec<(String, StubElement)>) {
        let host = url::Url::parse(url)
            .ok()
            .and_then(|u| u.host_str().map(|h| h.to_string()))
            .unwrap_or_else(|| "page".into());

        let title = format!("Stub · {host}");
        let body = format!(
            "# {title}\n\nThis is a **stub** page for `{url}`.\n\nUse a CDP/Servo backend for real content.\n"
        );

        // Placeholder interactive nodes so click/fill can be exercised in tests.
        let elements = vec![
            (
                "heading".into(),
                StubElement {
                    role: "heading".into(),
                    name: title.clone(),
                    value: None,
                },
            ),
            (
                "link".into(),
                StubElement {
                    role: "link".into(),
                    name: "Example link".into(),
                    value: Some("https://example.com".into()),
                },
            ),
            (
                "textbox".into(),
                StubElement {
                    role: "textbox".into(),
                    name: "Search".into(),
                    value: Some(String::new()),
                },
            ),
            (
                "button".into(),
                StubElement {
                    role: "button".into(),
                    name: "Submit".into(),
                    value: None,
                },
            ),
        ];

        (title, body, elements)
    }

    fn build_tree(tab: &StubTab) -> A11yNode {
        let children = tab
            .nodes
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
            name: tab.title.clone(),
            value: None,
            children,
        }
    }
}

impl Default for StubBackend {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl BrowserBackend for StubBackend {
    fn kind(&self) -> BackendKind {
        BackendKind::Stub
    }

    async fn navigate(&self, tab_id: &str, url: &str) -> Result<NavigateResult> {
        let mut tabs = self.tabs.lock().await;
        let tab = tabs
            .get_mut(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        let (title, body, elements) = Self::synthesize_page(url);
        tab.url = url.to_string();
        tab.title = title.clone();
        tab.body = body;
        tab.nodes.clear();
        for (_, el) in elements {
            let ref_id = self.next_ref();
            tab.nodes.insert(ref_id, el);
        }

        Ok(NavigateResult {
            url: url.to_string(),
            title,
            status: 200,
        })
    }

    async fn snapshot(&self, tab_id: &str) -> Result<Snapshot> {
        let tabs = self.tabs.lock().await;
        let tab = tabs
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;
        Ok(Snapshot {
            url: tab.url.clone(),
            title: tab.title.clone(),
            tree: Self::build_tree(tab),
        })
    }

    async fn markdown(&self, tab_id: &str) -> Result<String> {
        let tabs = self.tabs.lock().await;
        let tab = tabs
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;
        Ok(tab.body.clone())
    }

    async fn click(&self, tab_id: &str, ref_id: &str) -> Result<()> {
        let tabs = self.tabs.lock().await;
        let tab = tabs
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;
        if !tab.nodes.contains_key(ref_id) {
            return Err(KovaxError::RefNotFound(ref_id.into()));
        }
        Ok(())
    }

    async fn fill(&self, tab_id: &str, ref_id: &str, text: &str) -> Result<()> {
        let mut tabs = self.tabs.lock().await;
        let tab = tabs
            .get_mut(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;
        let el = tab
            .nodes
            .get_mut(ref_id)
            .ok_or_else(|| KovaxError::RefNotFound(ref_id.into()))?;
        if el.role != "textbox" && el.role != "searchbox" {
            return Err(KovaxError::InvalidArgument(format!(
                "ref `{ref_id}` role `{}` is not fillable",
                el.role
            )));
        }
        el.value = Some(text.to_string());
        Ok(())
    }

    async fn create_tab(&self, url: Option<&str>) -> Result<TabInfo> {
        let id = Uuid::new_v4().to_string();
        let initial_url = url.unwrap_or("about:blank").to_string();
        let (title, body, elements) = if initial_url == "about:blank" {
            (
                "New Tab".into(),
                "# New Tab\n\nBlank stub tab.\n".into(),
                Vec::new(),
            )
        } else {
            Self::synthesize_page(&initial_url)
        };

        let mut nodes = HashMap::new();
        for (_, el) in elements {
            nodes.insert(self.next_ref(), el);
        }

        let info = TabInfo {
            id: id.clone(),
            url: initial_url.clone(),
            title: title.clone(),
            active: true,
        };

        {
            let mut tabs = self.tabs.lock().await;
            tabs.insert(
                id.clone(),
                StubTab {
                    id: id.clone(),
                    url: initial_url,
                    title,
                    body,
                    nodes,
                },
            );
        }
        {
            let mut order = self.order.lock().await;
            order.push(id.clone());
        }
        {
            let mut active = self.active.lock().await;
            *active = Some(id);
        }

        Ok(info)
    }

    async fn close_tab(&self, tab_id: &str) -> Result<()> {
        {
            let mut tabs = self.tabs.lock().await;
            if tabs.remove(tab_id).is_none() {
                return Err(KovaxError::TabNotFound(tab_id.into()));
            }
        }
        {
            let mut order = self.order.lock().await;
            order.retain(|id| id != tab_id);
        }
        {
            let mut active = self.active.lock().await;
            if active.as_deref() == Some(tab_id) {
                let order = self.order.lock().await;
                *active = order.last().cloned();
            }
        }
        Ok(())
    }

    async fn list_tabs(&self) -> Result<Vec<TabInfo>> {
        let tabs = self.tabs.lock().await;
        let order = self.order.lock().await;
        let active = self.active.lock().await;
        Ok(order
            .iter()
            .filter_map(|id| tabs.get(id))
            .map(|t| TabInfo {
                id: t.id.clone(),
                url: t.url.clone(),
                title: t.title.clone(),
                active: active.as_deref() == Some(t.id.as_str()),
            })
            .collect())
    }

    async fn focus_tab(&self, tab_id: &str) -> Result<TabInfo> {
        let tabs = self.tabs.lock().await;
        let tab = tabs
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;
        let info = TabInfo {
            id: tab.id.clone(),
            url: tab.url.clone(),
            title: tab.title.clone(),
            active: true,
        };
        drop(tabs);
        *self.active.lock().await = Some(tab_id.to_string());
        Ok(info)
    }

    async fn screenshot(&self, tab_id: &str) -> Result<Vec<u8>> {
        let tabs = self.tabs.lock().await;
        if !tabs.contains_key(tab_id) {
            return Err(KovaxError::TabNotFound(tab_id.into()));
        }
        // Stub returns a minimal 1x1 PNG (transparent pixel).
        // Real backends return actual page screenshots.
        Ok(STUB_PNG.to_vec())
    }

    async fn get_cookies(&self, _tab_id: &str) -> Result<Vec<PersistedCookie>> {
        // Stub: no cookies
        Ok(Vec::new())
    }

    async fn set_cookies(&self, _tab_id: &str, _cookies: &[PersistedCookie]) -> Result<()> {
        // Stub: no-op
        Ok(())
    }

    async fn clear_cookies(&self, _tab_id: &str) -> Result<()> {
        // Stub: no-op
        Ok(())
    }

    async fn evaluate_js(&self, tab_id: &str, _script: &str) -> Result<serde_json::Value> {
        let tabs = self.tabs.lock().await;
        let tab = tabs
            .get(tab_id)
            .ok_or_else(|| KovaxError::TabNotFound(tab_id.into()))?;

        // Stub returns synthetic data based on the page
        Ok(serde_json::json!({
            "stub": true,
            "url": tab.url,
            "title": tab.title,
            "note": "Stub backend — JS evaluation returns synthetic data",
        }))
    }
}

/// Minimal valid 1x1 transparent PNG for the stub backend.
const STUB_PNG: &[u8] = &[
    0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, // PNG signature
    0x00, 0x00, 0x00, 0x0D, 0x49, 0x48, 0x44, 0x52, // IHDR length + type
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, // 1x1
    0x08, 0x06, 0x00, 0x00, 0x00, 0x1F, 0x15, 0xC4, // 8-bit RGBA
    0x89, // IHDR CRC
    0x00, 0x00, 0x00, 0x0A, 0x49, 0x44, 0x41, 0x54, // IDAT
    0x78, 0x9C, 0x62, 0x00, 0x01, 0x00, 0x00, 0x05, // compressed data
    0x00, 0x01, 0x0D, 0x0A, 0x2D, 0xB4, // CRC
    0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4E, 0x44, // IEND
    0xAE, 0x42, 0x60, 0x82,
];
