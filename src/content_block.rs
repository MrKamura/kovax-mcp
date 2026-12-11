//! Content blocking — block ads, trackers, and unwanted resources.
//!
//! Uses domain-based blocking with a built-in list of common tracker domains.
//! Can be extended with custom blocklists.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// Content blocking configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContentBlockConfig {
    /// Enable content blocking.
    pub enabled: bool,
    /// Additional domains to block (beyond built-in list).
    pub extra_block_domains: Vec<String>,
    /// Domains to never block (override built-in list).
    pub allow_domains: Vec<String>,
}

impl Default for ContentBlockConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            extra_block_domains: Vec::new(),
            allow_domains: Vec::new(),
        }
    }
}

/// Content blocker — checks URLs against block/allow lists.
pub struct ContentBlocker {
    block_domains: HashSet<String>,
    allow_domains: HashSet<String>,
    enabled: bool,
}

impl ContentBlocker {
    /// Create a new content blocker from config.
    pub fn new(config: &ContentBlockConfig) -> Self {
        let mut block_domains: HashSet<String> =
            BUILT_IN_BLOCKLIST.iter().map(|s| s.to_string()).collect();

        for domain in &config.extra_block_domains {
            block_domains.insert(domain.to_ascii_lowercase());
        }

        let allow_domains: HashSet<String> = config
            .allow_domains
            .iter()
            .map(|s| s.to_ascii_lowercase())
            .collect();

        Self {
            block_domains,
            allow_domains,
            enabled: config.enabled,
        }
    }

    /// Whether content blocking is enabled.
    pub fn enabled(&self) -> bool {
        self.enabled
    }

    /// Check if a URL should be blocked.
    /// Returns `true` if the URL's domain is in the block list.
    pub fn should_block(&self, url: &str) -> bool {
        if !self.enabled {
            return false;
        }

        let host = match extract_host(url) {
            Some(h) => h,
            None => return false,
        };

        // Allow list takes priority
        if self.allow_domains.contains(&host) {
            return false;
        }

        // Check exact match and parent domain match
        self.block_domains.contains(&host) || self.matches_subdomain(&host)
    }

    /// Check if host matches any blocked domain as a subdomain.
    /// e.g., "ads.doubleclick.net" matches blocked "doubleclick.net"
    fn matches_subdomain(&self, host: &str) -> bool {
        let parts: Vec<&str> = host.split('.').collect();
        // Try each possible parent domain
        for i in 1..parts.len() {
            let parent = parts[i..].join(".");
            if self.block_domains.contains(&parent) {
                return true;
            }
        }
        false
    }

    /// Number of blocked domains (for status reporting).
    pub fn blocked_count(&self) -> usize {
        self.block_domains.len()
    }
}

/// Extract hostname from a URL string.
fn extract_host(url: &str) -> Option<String> {
    url::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(|h| h.to_ascii_lowercase()))
}

/// Built-in blocklist of common ad/tracker domains.
/// Sourced from popular open blocklists (e.g., easyprivacy).
const BUILT_IN_BLOCKLIST: &[&str] = &[
    // Google ads/tracking
    "doubleclick.net",
    "googleadservices.com",
    "google-analytics.com",
    "googletagmanager.com",
    "googlesyndication.com",
    "adservice.google.com",
    // Facebook
    "facebook.net",
    "fbcdn.net",
    // Analytics
    "hotjar.com",
    "mixpanel.com",
    "amplitude.com",
    "segment.io",
    "segment.com",
    "branch.io",
    // Ad networks
    "adnxs.com",
    "advertising.com",
    "amazon-adsystem.com",
    "casalemedia.com",
    "openx.net",
    "pubmatic.com",
    "rubiconproject.com",
    "taboola.com",
    "outbrain.com",
    "criteo.com",
    "criteo.net",
    "moatads.com",
    "adsafeprotected.com",
    "doubleverify.com",
    "scorecardresearch.com",
    // Social trackers
    "connect.facebook.net",
    "platform.twitter.com",
    "snap.licdn.com",
    "pin.pinterest.com",
    // Cookie walls / consent
    "cookiebot.com",
    "onetrust.com",
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_blocks_nothing() {
        let config = ContentBlockConfig {
            enabled: false,
            ..Default::default()
        };
        let blocker = ContentBlocker::new(&config);
        assert!(!blocker.should_block("https://doubleclick.net/ad"));
    }

    #[test]
    fn enabled_blocks_known_trackers() {
        let config = ContentBlockConfig {
            enabled: true,
            ..Default::default()
        };
        let blocker = ContentBlocker::new(&config);
        assert!(blocker.should_block("https://doubleclick.net/ad"));
        assert!(blocker.should_block("https://google-analytics.com/collect"));
        assert!(blocker.should_block("https://connect.facebook.net/en.js"));
    }

    #[test]
    fn allows_normal_sites() {
        let config = ContentBlockConfig {
            enabled: true,
            ..Default::default()
        };
        let blocker = ContentBlocker::new(&config);
        assert!(!blocker.should_block("https://example.com"));
        assert!(!blocker.should_block("https://github.com"));
        assert!(!blocker.should_block("https://docs.rs"));
    }

    #[test]
    fn subdomain_matching() {
        let config = ContentBlockConfig {
            enabled: true,
            ..Default::default()
        };
        let blocker = ContentBlocker::new(&config);
        // Subdomain of blocked domain should also be blocked
        assert!(blocker.should_block("https://ads.doubleclick.net/pixel"));
        assert!(blocker.should_block("https://stats.google-analytics.com/collect"));
    }

    #[test]
    fn allow_list_overrides_block() {
        let config = ContentBlockConfig {
            enabled: true,
            extra_block_domains: vec!["tracker.com".into()],
            allow_domains: vec!["tracker.com".into()],
        };
        let blocker = ContentBlocker::new(&config);
        assert!(!blocker.should_block("https://tracker.com/beacon"));
    }

    #[test]
    fn extra_block_domains() {
        let config = ContentBlockConfig {
            enabled: true,
            extra_block_domains: vec!["myads.example.com".into()],
            ..Default::default()
        };
        let blocker = ContentBlocker::new(&config);
        assert!(blocker.should_block("https://myads.example.com/pixel"));
        assert!(!blocker.should_block("https://other.example.com/pixel"));
    }

    #[test]
    fn case_insensitive() {
        let config = ContentBlockConfig {
            enabled: true,
            ..Default::default()
        };
        let blocker = ContentBlocker::new(&config);
        assert!(blocker.should_block("https://DoubleClick.NET/ad"));
    }
}
