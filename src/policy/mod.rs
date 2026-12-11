//! URL and capability policy for agent browsing.

use crate::error::{KovaxError, Result};
use serde::{Deserialize, Serialize};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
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

    /// Async navigation check that also resolves DNS to defeat SSRF via
    /// hostnames that resolve to private/loopback/link-local addresses.
    ///
    /// Use this instead of [`check_navigation`] whenever the caller can await:
    /// a literal IP is checked synchronously, but a hostname is resolved and
    /// every returned address is validated. This closes the
    /// `evil.com -> 169.254.169.254` metadata-endpoint bypass.
    pub async fn check_navigation_resolved(&self, raw_url: &str) -> Result<Url> {
        // Reuse the synchronous scheme/host checks first (cheap, no I/O).
        let url = self.check_navigation(raw_url)?;

        if !self.config.block_private_networks {
            return Ok(url);
        }

        if let Some(host) = url.host_str() {
            // Resolve the hostname to every address and reject if ANY is private.
            // A literal IP parses directly; a hostname goes through DNS.
            if is_private_or_loopback(host) {
                return Err(KovaxError::PolicyDenied(format!(
                    "private/loopback host blocked: {host}"
                )));
            }

            // Strip IPv6 brackets before DNS lookup so literal IPv6 hosts resolve
            // cleanly; hostnames are unaffected.
            let lookup_host = host
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .unwrap_or(host);

            // Fail closed: if DNS resolution fails we cannot prove the host is
            // public, so we reject it. Chrome would otherwise resolve the name
            // itself and could reach a private address.
            let addrs =
                tokio::net::lookup_host((lookup_host, url.port_or_known_default().unwrap_or(443)))
                    .await
                    .map_err(|e| {
                        KovaxError::PolicyDenied(format!(
                            "DNS resolution failed for `{host}`: {e} (fail closed)"
                        ))
                    })?;

            for addr in addrs {
                if is_ip_private(addr.ip()) {
                    return Err(KovaxError::PolicyDenied(format!(
                        "host `{host}` resolves to a blocked address: {}",
                        addr.ip()
                    )));
                }
            }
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

    // IPv6 literals may arrive with or without brackets depending on the URL
    // parser (`[fd00::1]` vs `fd00::1`). Strip brackets so both parse as IP.
    let ip_str = h
        .strip_prefix('[')
        .and_then(|s| s.strip_suffix(']'))
        .unwrap_or(&h);

    if let Ok(ip) = ip_str.parse::<IpAddr>() {
        return is_ip_private(ip);
    }

    // Non-IP host: cannot be judged from the literal alone. The synchronous
    // path returns false here; DNS resolution is handled by
    // `check_navigation_resolved` for callers that can await.
    false
}

/// Classify an IP address as private / loopback / link-local / unspecified.
///
/// Covers the SSRF-relevant ranges that the literal-host check missed:
/// - IPv4-mapped IPv6 (`::ffff:a.b.c.d`) is unwrapped and re-checked as IPv4,
///   closing the `[::ffff:169.254.169.254]` metadata-endpoint bypass.
/// - IPv6 unique-local addresses (`fc00::/7`) and link-local (`fe80::/10`).
fn is_ip_private(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => is_ipv4_private(v4),
        IpAddr::V6(v6) => {
            // Unwrap IPv4-mapped (::ffff:x.x.x.x) and IPv4-translatable addresses
            // and apply the IPv4 rules, so an embedded private v4 is caught.
            if let Some(v4) = v6.to_ipv4_mapped() {
                return is_ipv4_private(v4);
            }
            is_ipv6_private(v6)
        }
    }
}

fn is_ipv4_private(v4: Ipv4Addr) -> bool {
    v4.is_loopback()
        || v4.is_private()
        || v4.is_link_local()
        || v4.is_unspecified()
        || v4.is_broadcast()
        // Carrier-grade NAT (100.64.0.0/10) and 0.0.0.0/8 are also internal.
        || (v4.octets()[0] == 100 && v4.octets()[1] >= 64 && v4.octets()[1] <= 127)
        || v4.octets()[0] == 0
}

fn is_ipv6_private(v6: Ipv6Addr) -> bool {
    if v6.is_loopback() || v6.is_unspecified() {
        return true;
    }
    let seg = v6.segments();
    // Unique-local addresses: fc00::/7 (first 7 bits = 1111110).
    if (seg[0] & 0xfe00) == 0xfc00 {
        return true;
    }
    // Link-local: fe80::/10.
    if (seg[0] & 0xffc0) == 0xfe80 {
        return true;
    }
    // IPv4-compatible IPv6 (::x.x.x.x) — deprecated but sometimes seen.
    if seg[0] == 0 && seg[1] == 0 && seg[2] == 0 && seg[3] == 0 && seg[4] == 0 {
        // ::1 is loopback (handled above); :: is unspecified (handled above).
        // Anything else in ::/96 embeds an IPv4 v4-mapped style address.
        let embedded = Ipv4Addr::new(
            (seg[5] >> 8) as u8,
            (seg[5] & 0xff) as u8,
            (seg[6] >> 8) as u8,
            (seg[6] & 0xff) as u8,
        );
        if is_ipv4_private(embedded) {
            return true;
        }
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

    #[test]
    fn blocks_ipv4_mapped_metadata_endpoint() {
        // [::ffff:169.254.169.254] must be caught as the metadata endpoint.
        let guard = PolicyGuard::new(PolicyConfig::default());
        assert!(guard
            .check_navigation("https://[::ffff:169.254.169.254]/")
            .is_err());
        assert!(guard
            .check_navigation("https://[::ffff:127.0.0.1]/")
            .is_err());
    }

    #[test]
    fn blocks_ipv6_ula_and_link_local() {
        let guard = PolicyGuard::new(PolicyConfig::default());
        // fc00::/7 unique-local
        assert!(guard.check_navigation("https://[fd00::1]/").is_err());
        assert!(guard.check_navigation("https://[fc00::1]/").is_err());
        // fe80::/10 link-local
        assert!(guard.check_navigation("https://[fe80::1]/").is_err());
    }

    #[test]
    fn is_ip_private_covers_cg_nat_and_broadcast() {
        assert!(is_ip_private(IpAddr::V4(Ipv4Addr::new(100, 64, 0, 1))));
        assert!(is_ip_private(IpAddr::V4(Ipv4Addr::new(255, 255, 255, 255))));
        assert!(is_ip_private(IpAddr::V4(Ipv4Addr::new(0, 0, 0, 0))));
        // Public address must NOT be private.
        assert!(!is_ip_private(IpAddr::V4(Ipv4Addr::new(8, 8, 8, 8))));
        assert!(!is_ip_private(IpAddr::V4(Ipv4Addr::new(1, 1, 1, 1))));
    }

    #[tokio::test]
    async fn resolves_and_blocks_private_dns_result() {
        // localhost resolves to a loopback address and must be blocked even
        // though the literal-host check alone would pass a resolvable name.
        let guard = PolicyGuard::new(PolicyConfig::default());
        // "localhost" is caught synchronously; verify the async path also works.
        assert!(guard
            .check_navigation_resolved("https://localhost/")
            .await
            .is_err());
    }
}
