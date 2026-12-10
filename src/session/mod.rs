//! Multi-session store — each agent conversation can own an isolated browsing session.

use crate::browser::{BrowserBackend, TabInfo};
use crate::error::{KovaxError, Result};
use crate::policy::PolicyGuard;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionInfo {
    pub id: String,
    pub label: Option<String>,
    pub tab_count: usize,
    pub active_tab: Option<String>,
}

struct Session {
    id: String,
    label: Option<String>,
    backend: Arc<dyn BrowserBackend>,
    active_tab: Option<String>,
}

pub struct SessionStore {
    sessions: Mutex<HashMap<String, Session>>,
    policy: Arc<PolicyGuard>,
    backend_factory: Arc<dyn Fn() -> Arc<dyn BrowserBackend> + Send + Sync>,
}

impl SessionStore {
    pub fn new(
        policy: Arc<PolicyGuard>,
        backend_factory: Arc<dyn Fn() -> Arc<dyn BrowserBackend> + Send + Sync>,
    ) -> Self {
        Self {
            sessions: Mutex::new(HashMap::new()),
            policy,
            backend_factory,
        }
    }

    pub fn policy(&self) -> &PolicyGuard {
        &self.policy
    }

    pub async fn create(&self, label: Option<String>) -> Result<SessionInfo> {
        let max = self.policy.config().max_sessions;
        let mut sessions = self.sessions.lock().await;
        if sessions.len() >= max {
            return Err(KovaxError::PolicyDenied(format!(
                "max_sessions ({max}) reached"
            )));
        }

        let id = Uuid::new_v4().to_string();
        let backend = (self.backend_factory)();
        let tab = backend.create_tab(None).await?;

        let info = SessionInfo {
            id: id.clone(),
            label: label.clone(),
            tab_count: 1,
            active_tab: Some(tab.id.clone()),
        };

        sessions.insert(
            id.clone(),
            Session {
                id,
                label,
                backend,
                active_tab: Some(tab.id),
            },
        );

        Ok(info)
    }

    pub async fn list(&self) -> Result<Vec<SessionInfo>> {
        let sessions = self.sessions.lock().await;
        let mut out = Vec::with_capacity(sessions.len());
        for s in sessions.values() {
            let tabs = s.backend.list_tabs().await?;
            out.push(SessionInfo {
                id: s.id.clone(),
                label: s.label.clone(),
                tab_count: tabs.len(),
                active_tab: s.active_tab.clone(),
            });
        }
        out.sort_by(|a, b| a.id.cmp(&b.id));
        Ok(out)
    }

    pub async fn close(&self, session_id: &str) -> Result<()> {
        let mut sessions = self.sessions.lock().await;
        if sessions.remove(session_id).is_none() {
            return Err(KovaxError::SessionNotFound(session_id.into()));
        }
        Ok(())
    }

    pub async fn require_active_tab(
        &self,
        session_id: &str,
    ) -> Result<(Arc<dyn BrowserBackend>, String)> {
        let mut sessions = self.sessions.lock().await;
        let s = sessions
            .get_mut(session_id)
            .ok_or_else(|| KovaxError::SessionNotFound(session_id.into()))?;

        if let Some(tab_id) = s.active_tab.clone() {
            return Ok((s.backend.clone(), tab_id));
        }

        let tabs = s.backend.list_tabs().await?;
        let tab = tabs
            .into_iter()
            .next()
            .ok_or_else(|| KovaxError::Backend("session has no tabs".into()))?;
        s.active_tab = Some(tab.id.clone());
        Ok((s.backend.clone(), tab.id))
    }

    pub async fn backend(&self, session_id: &str) -> Result<Arc<dyn BrowserBackend>> {
        let sessions = self.sessions.lock().await;
        sessions
            .get(session_id)
            .map(|s| s.backend.clone())
            .ok_or_else(|| KovaxError::SessionNotFound(session_id.into()))
    }

    pub async fn set_active_tab(&self, session_id: &str, tab_id: &str) -> Result<TabInfo> {
        let mut sessions = self.sessions.lock().await;
        let s = sessions
            .get_mut(session_id)
            .ok_or_else(|| KovaxError::SessionNotFound(session_id.into()))?;
        let info = s.backend.focus_tab(tab_id).await?;
        s.active_tab = Some(tab_id.to_string());
        Ok(info)
    }

    pub async fn ensure_default_session(&self) -> Result<String> {
        {
            let sessions = self.sessions.lock().await;
            if let Some(id) = sessions.keys().next().cloned() {
                return Ok(id);
            }
        }
        Ok(self.create(Some("default".into())).await?.id)
    }
}
