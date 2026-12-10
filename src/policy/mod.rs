//! URL and capability policy for agent browsing.

use crate::error::{KovaxError, Result};
use serde::{Deserialize, Serialize};
use url::Url;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyConfig {
    /// If non-empty, only these hostnames (exact or `*.suffix`) are allowed.
    pub allow_hosts: Vec<String>,
    pub block_private_networks: bool,
    pub allow_http: bool,
    pub allow_file: bool,
    pub allow_evaluate_js: bool,
    pub max_tabs_per_session: usize,
    pub max_sessions: usize,
    pub navigation_timeout_ms: u64,
}

impl Default for PolicyConfig {
    fn default() -> Self {
        Self {
            allow_hosts: Vec::new(),
            block_private_networks: true,
            allow_http: false,
            allow_file: false,
            allow_evaluate_js: false,
            max_tabs_per_session: 8,
            max_sessions: 16,
            navigation_timeout_ms: 30_000,
        }
    }
}

#[derive(Debug, Clone)]
pub struct PolicyGuard {
    config: PolicyConfig,
}

impl PolicyGuard {
    pub fn new(config: PolicyConfig) -> Self {
        Self { config }
    }

    pub fn config(&self) -> &PolicyConfig {
        &self.config
    }

    pub fn check_navigation(&self, raw_url: &str) -> Result<Url> {
        let url = Url::parse(raw_url)
            .map_err(|e| KovaxError::InvalidArgument(format!("invalid url: {e}")))?;

        match url.scheme() {
            "https" => {}
            "http" if self.config.allow_http => {}
            "file" if self.config.allow_file => {
                return Err(KovaxError::PolicyDenied(
                    "file:// is disabled (allow_file=false by default)".into(),
                ));
            }
            "file" => {
                return Err(KovaxError::PolicyDenied("file:// is not allowed".into()));
            }
            other => {
                return Err(KovaxError::PolicyDenied(format!(
                    "scheme `{other}` is not allowed"
                )));
            }
        }

        if let Some(host) = url.host_str() {
            if self.config.block_private_networks && is_private_or_loopback(host) {
                return Err(KovaxError::PolicyDenied(format!(
                    "private/loopback host blocked: {host}"
                )));
            }

            if !self.config.allow_hosts.is_empty() && !host_allowed(host, &self.config.allow_hosts)
            {
                return Err(KovaxError::PolicyDenied(format!(
                    "host `{host}` is not in allow_hosts"
                )));
            }
        } else if url.scheme() != "file" {
            return Err(KovaxError::InvalidArgument("url missing host".into()));
        }

        Ok(url)
    }

    pub fn check_evaluate_js(&self) -> Result<()> {
        if self.config.allow_evaluate_js {
            Ok(())
        } else {
            Err(KovaxError::PolicyDenied(
                "evaluate_js is disabled by policy".into(),
            ))
        }
    }
}

fn host_allowed(host: &str, allow: &[String]) -> bool {
    let host = host.to_ascii_lowercase();
    allow.iter().any(|pattern| {
        let p = pattern.to_ascii_lowercase();
        if let Some(suffix) = p.strip_prefix("*.") {
            host == suffix || host.ends_with(&format!(".{suffix}"))
        } else {
            host == p
        }
    })
}

fn is_private_or_loopback(host: &str) -> bool {
    let h = host.to_ascii_lowercase();
    if h == "localhost" || h.ends_with(".localhost") || h == "0.0.0.0" {
        return true;
    }

    if let Ok(ip) = h.parse::<std::net::IpAddr>() {
        return match ip {
            std::net::IpAddr::V4(v4) => {
                v4.is_loopback()
                    || v4.is_private()
                    || v4.is_link_local()
                    || v4.is_unspecified()
                    || v4.octets()[0] == 169 && v4.octets()[1] == 254
            }
            std::net::IpAddr::V6(v6) => v6.is_loopback() || v6.is_unspecified(),
        };
    }

    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn allows_https_public() {
        let guard = PolicyGuard::new(PolicyConfig::default());
        assert!(guard.check_navigation("https://example.com/x").is_ok());
    }

    #[test]
    fn blocks_localhost_by_default() {
        let guard = PolicyGuard::new(PolicyConfig::default());
        assert!(guard.check_navigation("https://localhost/admin").is_err());
        assert!(guard.check_navigation("http://127.0.0.1/").is_err());
    }

    #[test]
    fn blocks_http_by_default() {
        let guard = PolicyGuard::new(PolicyConfig::default());
        assert!(guard.check_navigation("http://example.com").is_err());
    }

    #[test]
    fn allowlist_works() {
        let mut cfg = PolicyConfig::default();
        cfg.allow_hosts = vec!["example.com".into(), "*.github.com".into()];
        let guard = PolicyGuard::new(cfg);
        assert!(guard.check_navigation("https://example.com").is_ok());
        assert!(guard.check_navigation("https://api.github.com").is_ok());
        assert!(guard.check_navigation("https://evil.com").is_err());
    }
}
