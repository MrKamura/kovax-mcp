//! Cookie persistence — saves/loads cookies to disk per session label.
//!
//! Cookies are stored as JSON files in a configurable directory.
//! When a session is created with a known label, its cookies are loaded.
//! When a session is closed, its cookies are saved.

use crate::browser::PersistedCookie;
use crate::error::{KovaxError, Result};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Persistent cookie store backed by the filesystem.
pub struct CookieStore {
    dir: PathBuf,
    enabled: bool,
}

/// On-disk format for a saved cookie set.
#[derive(Debug, Clone, Serialize, Deserialize)]
struct SavedCookies {
    /// Unix timestamp when saved.
    saved_at: u64,
    cookies: Vec<PersistedCookie>,
}

impl CookieStore {
    /// Create a new cookie store. If `dir` is empty, persistence is disabled.
    pub fn new(dir: &str) -> Self {
        if dir.is_empty() {
            return Self {
                dir: PathBuf::new(),
                enabled: false,
            };
        }

        let dir = PathBuf::from(dir);
        // Ensure directory exists
        if let Err(e) = std::fs::create_dir_all(&dir) {
            tracing::warn!("cookie store: failed to create {}: {e}", dir.display());
            return Self {
                dir: PathBuf::new(),
                enabled: false,
            };
        }

        Self { dir, enabled: true }
    }

    /// Whether cookie persistence is enabled.
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Load cookies for a named profile (session label).
    pub fn load(&self, label: &str) -> Result<Vec<PersistedCookie>> {
        if !self.enabled {
            return Ok(Vec::new());
        }

        let path = self.profile_path(label);
        if !path.exists() {
            return Ok(Vec::new());
        }

        let content = std::fs::read_to_string(&path).map_err(|e| {
            KovaxError::Backend(format!(
                "cookie store: failed to read {}: {e}",
                path.display()
            ))
        })?;

        let saved: SavedCookies = serde_json::from_str(&content).map_err(|e| {
            KovaxError::Backend(format!(
                "cookie store: failed to parse {}: {e}",
                path.display()
            ))
        })?;

        tracing::info!(
            "cookie store: loaded {} cookies for profile '{}'",
            saved.cookies.len(),
            label
        );

        Ok(saved.cookies)
    }

    /// Save cookies for a named profile.
    pub fn save(&self, label: &str, cookies: &[PersistedCookie]) -> Result<()> {
        if !self.enabled || cookies.is_empty() {
            return Ok(());
        }

        let path = self.profile_path(label);
        let saved = SavedCookies {
            saved_at: now_secs(),
            cookies: cookies.to_vec(),
        };

        let json = serde_json::to_string_pretty(&saved)
            .map_err(|e| KovaxError::Backend(format!("cookie store: serialize failed: {e}")))?;

        std::fs::write(&path, json).map_err(|e| {
            KovaxError::Backend(format!(
                "cookie store: failed to write {}: {e}",
                path.display()
            ))
        })?;

        tracing::info!(
            "cookie store: saved {} cookies for profile '{}'",
            cookies.len(),
            label
        );

        Ok(())
    }

    /// Delete saved cookies for a profile.
    pub fn delete(&self, label: &str) -> Result<()> {
        if !self.enabled {
            return Ok(());
        }

        let path = self.profile_path(label);
        if path.exists() {
            std::fs::remove_file(&path).map_err(|e| {
                KovaxError::Backend(format!(
                    "cookie store: failed to delete {}: {e}",
                    path.display()
                ))
            })?;
            tracing::info!("cookie store: deleted profile '{}'", label);
        }

        Ok(())
    }

    /// List all saved profile names.
    pub fn list_profiles(&self) -> Vec<String> {
        if !self.enabled {
            return Vec::new();
        }

        let mut profiles = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&self.dir) {
            for entry in entries.flatten() {
                if let Some(name) = entry.file_name().to_str() {
                    if name.ends_with(".json") {
                        profiles.push(name.trim_end_matches(".json").to_string());
                    }
                }
            }
        }
        profiles.sort();
        profiles
    }

    fn profile_path(&self, label: &str) -> PathBuf {
        // Sanitize label for filesystem
        let safe: String = label
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();
        self.dir.join(format!("{safe}.json"))
    }
}

fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_store_does_nothing() {
        let store = CookieStore::new("");
        assert!(!store.enabled());
        assert!(store.load("test").unwrap().is_empty());
        assert!(store.save("test", &[]).is_ok());
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = std::env::temp_dir().join("kovax_test_cookies");
        let _ = std::fs::remove_dir_all(&dir);
        let store = CookieStore::new(dir.to_str().unwrap());
        assert!(store.enabled());

        let cookies = vec![
            PersistedCookie {
                name: "session".into(),
                value: "abc123".into(),
                domain: ".example.com".into(),
                path: "/".into(),
                secure: true,
                http_only: true,
                expires: None,
            },
            PersistedCookie {
                name: "csrf".into(),
                value: "token456".into(),
                domain: "example.com".into(),
                path: "/".into(),
                secure: false,
                http_only: false,
                expires: Some(1735689600.0),
            },
        ];

        store.save("test-profile", &cookies).unwrap();

        let loaded = store.load("test-profile").unwrap();
        assert_eq!(loaded.len(), 2);
        assert_eq!(loaded[0].name, "session");
        assert_eq!(loaded[0].value, "abc123");
        assert_eq!(loaded[1].name, "csrf");
        assert_eq!(loaded[1].expires, Some(1735689600.0));

        // Cleanup
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_nonexistent_returns_empty() {
        let dir = std::env::temp_dir().join("kovax_test_cookies_empty");
        let _ = std::fs::remove_dir_all(&dir);
        let store = CookieStore::new(dir.to_str().unwrap());

        let cookies = store.load("nonexistent").unwrap();
        assert!(cookies.is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn list_profiles() {
        let dir = std::env::temp_dir().join("kovax_test_cookies_list");
        let _ = std::fs::remove_dir_all(&dir);
        let store = CookieStore::new(dir.to_str().unwrap());

        store
            .save(
                "alpha",
                &[PersistedCookie {
                    name: "a".into(),
                    value: "1".into(),
                    domain: ".a.com".into(),
                    path: "/".into(),
                    secure: false,
                    http_only: false,
                    expires: None,
                }],
            )
            .unwrap();

        store
            .save(
                "beta",
                &[PersistedCookie {
                    name: "b".into(),
                    value: "2".into(),
                    domain: ".b.com".into(),
                    path: "/".into(),
                    secure: false,
                    http_only: false,
                    expires: None,
                }],
            )
            .unwrap();

        let profiles = store.list_profiles();
        assert_eq!(profiles, vec!["alpha", "beta"]);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn delete_profile() {
        let dir = std::env::temp_dir().join("kovax_test_cookies_del");
        let _ = std::fs::remove_dir_all(&dir);
        let store = CookieStore::new(dir.to_str().unwrap());

        store
            .save(
                "temp",
                &[PersistedCookie {
                    name: "x".into(),
                    value: "1".into(),
                    domain: ".x.com".into(),
                    path: "/".into(),
                    secure: false,
                    http_only: false,
                    expires: None,
                }],
            )
            .unwrap();

        assert!(!store.load("temp").unwrap().is_empty());
        store.delete("temp").unwrap();
        assert!(store.load("temp").unwrap().is_empty());

        let _ = std::fs::remove_dir_all(&dir);
    }
}
