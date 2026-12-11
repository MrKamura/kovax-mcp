//! Rate limiter — token bucket per session to prevent abuse.

use crate::error::{KovaxError, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::time::Instant;

/// Rate limit configuration.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RateLimitConfig {
    /// Maximum navigations per minute per session. 0 = unlimited.
    pub max_navigations_per_min: u32,
    /// Maximum snapshots per minute per session. 0 = unlimited.
    pub max_snapshots_per_min: u32,
    /// Maximum clicks per minute per session. 0 = unlimited.
    pub max_clicks_per_min: u32,
    /// Maximum fills per minute per session. 0 = unlimited.
    pub max_fills_per_min: u32,
}

impl Default for RateLimitConfig {
    fn default() -> Self {
        Self {
            max_navigations_per_min: 60,
            max_snapshots_per_min: 120,
            max_clicks_per_min: 120,
            max_fills_per_min: 60,
        }
    }
}

/// Token bucket for a single action type.
struct TokenBucket {
    tokens: f64,
    max_tokens: f64,
    refill_rate: f64, // tokens per second
    last_refill: Instant,
}

impl TokenBucket {
    fn new(max_per_min: u32) -> Self {
        let max = max_per_min as f64;
        Self {
            tokens: max,
            max_tokens: max,
            refill_rate: max / 60.0,
            last_refill: Instant::now(),
        }
    }

    fn try_consume(&mut self) -> bool {
        self.refill();
        if self.tokens >= 1.0 {
            self.tokens -= 1.0;
            true
        } else {
            false
        }
    }

    fn refill(&mut self) {
        let now = Instant::now();
        let elapsed = now.duration_since(self.last_refill).as_secs_f64();
        self.tokens = (self.tokens + elapsed * self.refill_rate).min(self.max_tokens);
        self.last_refill = now;
    }
}

/// Per-session rate limiter state.
struct SessionLimits {
    buckets: HashMap<String, TokenBucket>,
}

/// Rate limiter — tracks per-session action rates.
pub struct RateLimiter {
    config: RateLimitConfig,
    sessions: std::sync::Mutex<HashMap<String, SessionLimits>>,
}

impl RateLimiter {
    pub fn new(config: RateLimitConfig) -> Self {
        Self {
            config,
            sessions: std::sync::Mutex::new(HashMap::new()),
        }
    }

    /// Check if an action is allowed for the given session.
    /// Returns `Ok(())` if allowed, `Err` if rate limited.
    pub fn check(&self, session_id: &str, action: &str) -> Result<()> {
        let max = match action {
            "navigate" => self.config.max_navigations_per_min,
            "snapshot" => self.config.max_snapshots_per_min,
            "click" => self.config.max_clicks_per_min,
            "fill" => self.config.max_fills_per_min,
            _ => return Ok(()), // unknown actions are not rate-limited
        };

        if max == 0 {
            return Ok(()); // unlimited
        }

        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        let limits = sessions
            .entry(session_id.to_string())
            .or_insert_with(|| SessionLimits {
                buckets: HashMap::new(),
            });

        let bucket = limits
            .buckets
            .entry(action.to_string())
            .or_insert_with(|| TokenBucket::new(max));

        if bucket.try_consume() {
            Ok(())
        } else {
            Err(KovaxError::PolicyDenied(format!(
                "rate limit exceeded: max {max} {action}/min per session"
            )))
        }
    }

    /// Remove tracking state for a session (call on session close).
    pub fn remove_session(&self, session_id: &str) {
        let mut sessions = self.sessions.lock().unwrap_or_else(|e| e.into_inner());
        sessions.remove(session_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unlimited_allows_all() {
        let config = RateLimitConfig {
            max_navigations_per_min: 0,
            ..Default::default()
        };
        let limiter = RateLimiter::new(config);
        for _ in 0..1000 {
            assert!(limiter.check("s1", "navigate").is_ok());
        }
    }

    #[test]
    fn rate_limit_blocks_excess() {
        let config = RateLimitConfig {
            max_navigations_per_min: 3,
            ..Default::default()
        };
        let limiter = RateLimiter::new(config);

        assert!(limiter.check("s1", "navigate").is_ok());
        assert!(limiter.check("s1", "navigate").is_ok());
        assert!(limiter.check("s1", "navigate").is_ok());
        // 4th should fail
        assert!(limiter.check("s1", "navigate").is_err());
    }

    #[test]
    fn different_sessions_independent() {
        let config = RateLimitConfig {
            max_navigations_per_min: 2,
            ..Default::default()
        };
        let limiter = RateLimiter::new(config);

        assert!(limiter.check("s1", "navigate").is_ok());
        assert!(limiter.check("s1", "navigate").is_ok());
        assert!(limiter.check("s1", "navigate").is_err());

        // s2 should still have tokens
        assert!(limiter.check("s2", "navigate").is_ok());
    }

    #[test]
    fn different_actions_independent() {
        let config = RateLimitConfig {
            max_navigations_per_min: 1,
            max_snapshots_per_min: 1,
            ..Default::default()
        };
        let limiter = RateLimiter::new(config);

        assert!(limiter.check("s1", "navigate").is_ok());
        assert!(limiter.check("s1", "navigate").is_err());
        // snapshot has its own bucket
        assert!(limiter.check("s1", "snapshot").is_ok());
    }

    #[test]
    fn remove_session_resets() {
        let config = RateLimitConfig {
            max_navigations_per_min: 1,
            ..Default::default()
        };
        let limiter = RateLimiter::new(config);

        assert!(limiter.check("s1", "navigate").is_ok());
        assert!(limiter.check("s1", "navigate").is_err());

        limiter.remove_session("s1");
        assert!(limiter.check("s1", "navigate").is_ok());
    }
}
