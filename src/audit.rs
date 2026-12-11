//! Audit log — structured JSON-lines logging of every agent action.
//!
//! Each action (navigate, click, fill, snapshot, etc.) is recorded with
//! timestamp, session, target, policy decision, and duration.

use serde::Serialize;
use std::io::Write;
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

/// A single audit event.
#[derive(Debug, Clone, Serialize)]
pub struct AuditEvent {
    pub timestamp: u64,
    pub session_id: String,
    pub action: String,
    pub target: String,
    pub policy_decision: String,
    pub duration_ms: u64,
    pub success: bool,
    pub error: Option<String>,
}

/// Audit log writer — appends JSON lines to a file.
pub struct AuditLog {
    writer: Mutex<Box<dyn Write + Send>>,
    enabled: bool,
}

impl AuditLog {
    /// Create a new audit log writing to the given path.
    /// If `path` is empty or `None`, audit logging is disabled.
    pub fn new(path: Option<&str>) -> Self {
        match path {
            Some(p) if !p.is_empty() => {
                match std::fs::OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open(p)
                {
                    Ok(file) => Self {
                        writer: Mutex::new(Box::new(file)),
                        enabled: true,
                    },
                    Err(e) => {
                        tracing::warn!("failed to open audit log {p}: {e}, disabling");
                        Self {
                            writer: Mutex::new(Box::new(std::io::sink())),
                            enabled: false,
                        }
                    }
                }
            }
            _ => Self {
                writer: Mutex::new(Box::new(std::io::sink())),
                enabled: false,
            },
        }
    }

    /// Whether audit logging is enabled.
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Log an audit event.
    pub fn log(&self, event: AuditEvent) {
        if !self.enabled {
            return;
        }
        if let Ok(json) = serde_json::to_string(&event) {
            if let Ok(mut writer) = self.writer.lock() {
                let _ = writeln!(writer, "{json}");
                let _ = writer.flush();
            }
        }
    }

    /// Convenience: log a successful action.
    pub fn log_ok(&self, session_id: &str, action: &str, target: &str, duration_ms: u64) {
        self.log(AuditEvent {
            timestamp: now_ms(),
            session_id: session_id.to_string(),
            action: action.to_string(),
            target: target.to_string(),
            policy_decision: "allow".to_string(),
            duration_ms,
            success: true,
            error: None,
        });
    }

    /// Convenience: log a denied action.
    pub fn log_denied(&self, session_id: &str, action: &str, target: &str, reason: &str) {
        self.log(AuditEvent {
            timestamp: now_ms(),
            session_id: session_id.to_string(),
            action: action.to_string(),
            target: target.to_string(),
            policy_decision: "deny".to_string(),
            duration_ms: 0,
            success: false,
            error: Some(reason.to_string()),
        });
    }

    /// Convenience: log a failed action.
    pub fn log_error(
        &self,
        session_id: &str,
        action: &str,
        target: &str,
        error: &str,
        duration_ms: u64,
    ) {
        self.log(AuditEvent {
            timestamp: now_ms(),
            session_id: session_id.to_string(),
            action: action.to_string(),
            target: target.to_string(),
            policy_decision: "allow".to_string(),
            duration_ms,
            success: false,
            error: Some(error.to_string()),
        });
    }
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as u64
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_log_does_nothing() {
        let log = AuditLog::new(None);
        assert!(!log.enabled());
        log.log_ok("s1", "navigate", "https://example.com", 100);
    }

    #[test]
    fn event_serializes() {
        let event = AuditEvent {
            timestamp: 1234567890,
            session_id: "test-session".into(),
            action: "navigate".into(),
            target: "https://example.com".into(),
            policy_decision: "allow".into(),
            duration_ms: 150,
            success: true,
            error: None,
        };
        let json = serde_json::to_string(&event).unwrap();
        assert!(json.contains("test-session"));
        assert!(json.contains("navigate"));
        assert!(json.contains("example.com"));
    }
}
