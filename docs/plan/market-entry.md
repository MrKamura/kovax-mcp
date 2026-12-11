# Kovax MCP — Go-to-Market Plan

**Version**: 1.0  
**Date**: 2026-12-11  
**Status**: Draft

---

## 1. Vision and Positioning

### Mission

Give AI agents **safe, cheap, and native** access to the web via MCP — no cloud, no data leaks, no fragile CSS selectors.

### Positioning

> **Kovax** is a browser runtime for AI agents. Not Chrome for humans, not a Python wrapper, but a native MCP server in Rust with strict security policy out of the box.

### Target Niche

**Enterprise / Security-sensitive AI agent systems** that need:
- On-premise browser access (no cloud)
- Policy enforcement (blocking private networks, file://, JS eval)
- Audit of agent actions
- A single binary for deployment
- MCP-native integration (Cursor, Claude Desktop, Zed, custom agents)

### Differentiation from Competitors

| | Kovax | Browser Use | OpenAI Operator | Firecrawl |
|---|---|---|---|---|
| **Core** | Rust, single .exe | Python, pip | Cloud | Cloud, API |
| **MCP** | Native | Via wrapper | No | No |
| **Policy** | Rich (allow_hosts, private net, JS eval gate) | Minimal | Basic | URL filters |
| **Deploy** | Copy .exe | pip + dependencies | SaaS | SaaS |
| **Security** | On-premise, audit | On-premise | Cloud | Cloud |
| **Observation** | a11y + markdown (cheap) | Screenshots + a11y | Screenshots | HTML → markdown |

---

## 2. Current Project State

### Done ✅

| Component | Status | Files |
|-----------|--------|-------|
| MCP stdio server (rmcp 3.13) | ✅ | `src/mcp/server.rs` |
| PolicyGuard (URL, private net, scheme) | ✅ | `src/policy/mod.rs` |
| SessionStore (multi-session) | ✅ | `src/session/mod.rs` |
| StubBackend (dev / tests) | ✅ | `src/browser/stub.rs` |
| CdpBackend (real Chromium) | ✅ | `src/browser/cdp.rs` |
| MCP tools (goto, snapshot, markdown, click, fill, tabs, status) | ✅ | `src/mcp/server.rs` |
| Configuration (default.toml) | ✅ | `config/default.toml` |
| Documentation (README, architecture) | ✅ | `README.md`, `docs/` |
| Unit tests (policy) | ✅ | 4 tests in `src/policy/mod.rs` |

### Not Done ❌

| Component | Priority | Estimate |
|-----------|----------|----------|
| Screenshots | P0 | 2 days |
| HTTP transport (Streamable HTTP) | P0 | 3 days |
| Integration tests with Chrome | P0 | 3 days |
| Docker image | P0 | 1 day |
| Config loading from TOML | P1 | 2 days |
| Lightpanda backend | P1 | 5 days |
| Python SDK | P1 | 5 days |
| Content blocking | P2 | 3 days |
| Cookie / session persistence | P2 | 3 days |
| Proxy support | P2 | 2 days |
| Web UI for debugging | P3 | 10 days |
| Servo embed | P4 | 15+ days |

### Implemented in v0.5.0 ✅

| Component | Status |
|-----------|--------|
| Firefox backend (WebDriver BiDi) | ✅ |

---

## 3. Go-to-Market Phases

### Phase 0: Stabilization (Weeks 1–2)

**Goal**: Bring the project to a "ready to show" state.

#### Tasks

| # | Task | Files | Estimate |
|---|------|-------|----------|
| 0.1 | CDP backend integration tests | `tests/cdp_integration.rs` | 3 days |
| 0.2 | Screenshots (`page.screenshot()`) | `src/browser/cdp.rs`, `src/mcp/server.rs` | 2 days |
| 0.3 | Load `config/default.toml` on startup | `src/main.rs`, new `src/config.rs` | 2 days |
| 0.4 | Chrome error handling (crash, timeout) | `src/browser/cdp.rs` | 1 day |
| 0.5 | CI: GitHub Actions (build + test + lint) | `.github/workflows/ci.yml` | 1 day |
| 0.6 | CHANGELOG.md | `CHANGELOG.md` | 0.5 days |

#### Exit Criteria

- [ ] `cargo test` passes all tests (unit + integration)
- [ ] `KOVAX_BACKEND=cdp` works with real Chrome on Windows/Linux/macOS
- [ ] `snapshot` returns a correct a11y tree from real pages
- [ ] `click` / `fill` work on real forms
- [ ] CI is green on all platforms

#### Task Details

**0.1 CDP Integration Tests**

```rust
// tests/cdp_integration.rs
#[tokio::test]
async fn test_navigate_and_snapshot() {
    let backend = CdpBackend::new(CdpConfig::default()).await.unwrap();
    let tab = backend.create_tab(None).await.unwrap();
    let result = backend.navigate(&tab.id, "https://example.com").await.unwrap();
    assert_eq!(result.status, 200);
    
    let snap = backend.snapshot(&tab.id).await.unwrap();
    assert!(!snap.tree.children.is_empty());
}

#[tokio::test]
async fn test_fill_and_click() {
    // ... test on a real form
}
```

**0.2 Screenshots**

Add to the `BrowserBackend` trait:
```rust
async fn screenshot(&self, tab_id: &str) -> Result<Vec<u8>>;
```

In the CDP backend:
```rust
async fn screenshot(&self, tab_id: &str) -> Result<Vec<u8>> {
    let page = self.get_page(tab_id).await?;
    page.screenshot(ScreenshotParams::builder().build()).await
        .map_err(|e| KovaxError::Backend(e.to_string()))
}
```

New MCP tool: `screenshot` → returns base64 PNG.

**0.3 Config Loading**

```rust
// src/config.rs
#[derive(Deserialize)]
pub struct AppConfig {
    pub policy: PolicyConfig,
    pub backend: BackendSection,
    pub observation: ObservationConfig,
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        // 1. Try config/default.toml
        // 2. Try KOVAX_CONFIG env var
        // 3. Fall back to defaults
    }
}
```

**0.5 CI**

```yaml
# .github/workflows/ci.yml
name: CI
on: [push, pull_request]
jobs:
  check:
    strategy:
      matrix:
        os: [ubuntu-latest, windows-latest, macos-latest]
    runs-on: ${{ matrix.os }}
    steps:
      - uses: actions/checkout@v4
      - uses: dtolnay/rust-toolchain@stable
      - run: cargo check
      - run: cargo test
      - run: cargo clippy -- -D warnings
```

---

### Phase 1: MVP for Early Users (Weeks 3–6)

**Goal**: Launch v0.2.0, attract first users.

#### Tasks

| # | Task | Estimate |
|---|------|----------|
| 1.1 | Streamable HTTP transport | 3 days |
| 1.2 | Docker image (multi-stage, Alpine) | 1 day |
| 1.3 | Lightpanda backend (alpha) | 5 days |
| 1.4 | Python SDK (wrapper over MCP) | 5 days |
| 1.5 | Documentation: Quick Start, Deployment Guide | 2 days |
| 1.6 | Landing page (GitHub Pages) | 2 days |
| 1.7 | Publish to crates.io | 1 day |
| 1.8 | Pre-built binaries (GitHub Releases) | 1 day |

#### Exit Criteria

- [ ] Kovax runs as a Docker container
- [ ] HTTP transport allows remote connections
- [ ] Python SDK allows writing agents in Python
- [ ] `cargo install kovax-mcp` works
- [ ] Presets for Cursor, Claude Desktop, Zed
- [ ] 10+ GitHub stars (early users)

#### Task Details

**1.1 Streamable HTTP Transport**

rmcp supports Streamable HTTP. Needed:

```rust
// src/main.rs
let transport = match std::env::var("KOVAX_TRANSPORT") {
    Ok(t) if t == "http" => {
        let port: u16 = std::env::var("KOVAX_PORT")
            .ok().and_then(|p| p.parse().ok()).unwrap_or(3000);
        Box::new(StreamableHttpServerConfig::new(port))
    }
    _ => Box::new(StdioServerTransport::new()),
};
```

**1.2 Docker Image**

```dockerfile
# Dockerfile
FROM rust:1.85-slim AS builder
WORKDIR /app
COPY . .
RUN cargo build --release

FROM debian:bookworm-slim
RUN apt-get update && apt-get install -y chromium && rm -rf /var/lib/apt/lists/*
COPY --from=builder /app/target/release/kovax-mcp /usr/local/bin/
ENV KOVAX_BACKEND=cdp
ENTRYPOINT ["kovax-mcp"]
```

**1.3 Lightpanda Backend**

Lightpanda is a lightweight headless browser (~10MB vs ~300MB Chrome). Supported via the same CDP protocol:

```rust
// src/browser/lightpanda.rs
pub struct LightpandaBackend {
    // Same CDP, but to a lightweight browser
    config: LightpandaConfig,
}
```

**1.4 Python SDK**

```python
# kovax_sdk/client.py
class KovaxClient:
    def __init__(self, binary_path: str = "kovax-mcp"):
        self._process = subprocess.Popen(
            [binary_path],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
        )
    
    async def goto(self, url: str, session_id: str = None):
        return await self._call("goto", {"url": url, "session_id": session_id})
    
    async def snapshot(self, session_id: str = None):
        return await self._call("snapshot", {"session_id": session_id})
```

Use the `mcp` Python SDK for transport.

**1.8 Pre-built Binaries**

GitHub Actions matrix build:
- `kovax-mcp-linux-x86_64` 
- `kovax-mcp-windows-x86_64.exe`
- `kovax-mcp-macos-aarch64`
- `kovax-mcp-macos-x86_64`

---

### Phase 2: Enterprise-ready (Weeks 7–12)

**Goal**: Attract enterprise users, define monetization.

#### Tasks

| # | Task | Estimate |
|---|------|----------|
| 2.1 | Audit log (every action → JSON lines) | 3 days |
| 2.2 | Content blocking (ads, trackers) | 3 days |
| 2.3 | Cookie / session persistence | 3 days |
| 2.4 | Proxy support (HTTP, SOCKS5) | 2 days |
| 2.5 | Rate limiting per session | 2 days |
| 2.6 | RBAC (role-based access control) | 5 days |
| 2.7 | Kubernetes Helm chart | 3 days |
| 2.8 | Security audit (external) | 5 days |
| 2.9 | Benchmark suite (latency, memory, throughput) | 3 days |

#### Exit Criteria

- [ ] Audit log covers all actions
- [ ] Content blocking works (AdBlock list)
- [ ] Proxy + cookie persistence work together
- [ ] Kubernetes chart deploys to GKE/EKS
- [ ] Benchmark: <100ms snapshot, <50MB RAM per session
- [ ] 3+ enterprise pilots

#### Task Details

**2.1 Audit Log**

```rust
// src/audit.rs
pub struct AuditLog {
    writer: Mutex<std::fs::File>,
}

impl AuditLog {
    pub fn log(&self, event: AuditEvent) {
        let line = serde_json::to_string(&event).unwrap();
        // write to file
    }
}

#[derive(Serialize)]
pub struct AuditEvent {
    pub timestamp: String,
    pub session_id: String,
    pub action: String,  // "navigate", "click", "fill", "snapshot"
    pub target: String,  // URL, ref_id
    pub policy_decision: String,  // "allow", "deny"
    pub duration_ms: u64,
}
```

**2.2 Content Blocking**

Use the CDP `Fetch` domain for blocking:
- Ad domains
- Trackers
- Scripts (by policy)

```rust
// Add to PolicyGuard:
pub fn should_block_request(&self, url: &str) -> bool {
    // Check against blocklist
    // Check content-type rules
}
```

**2.5 Rate Limiting**

```rust
pub struct RateLimiter {
    limits: HashMap<String, TokenBucket>,
}

impl RateLimiter {
    pub fn check(&mut self, session_id: &str) -> Result<()> {
        // Token bucket per session
        // Max N navigations per minute
        // Max M snapshots per minute
    }
}
```

---

### Phase 3: Scaling (Weeks 13–24)

**Goal**: Become the standard browser runtime for the MCP ecosystem.

#### Tasks

| # | Task | Estimate |
|---|------|----------|
| 3.1 | Firefox backend (WebDriver BiDi) | 7 days |
| 3.2 | Form detection / auto-fill | 5 days |
| 3.3 | Network summary tool | 3 days |
| 3.4 | JavaScript SDK (npm) | 5 days |
| 3.5 | TypeScript type definitions | 2 days |
| 3.6 | Plugin system (custom extractors) | 10 days |
| 3.7 | Servo embed (experiment) | 15 days |
| 3.8 | Community: Discord, examples repo | 3 days |
| 3.9 | Conference talk / blog posts | 5 days |

#### Exit Criteria

- [ ] 100+ GitHub stars
- [ ] 3+ backend options (stub, CDP, Lightpanda)
- [ ] SDKs for Rust, Python, TypeScript
- [ ] Plugin API is stable
- [ ] 10+ community contributors

---

## 4. Monetization

### Model: Open-core + Enterprise

| Tier | Price | What's Included |
|------|-------|-----------------|
| **Community** | Free (MIT) | Core: MCP server, stub + CDP backend, policy, sessions |
| **Pro** | $29/mo per seat | Audit log, content blocking, rate limiting, priority support |
| **Enterprise** | Custom | RBAC, SSO, Kubernetes chart, SLA, security audit report |

### What's in open-source (always free)

- MCP server (stdio + HTTP)
- Stub + CDP backend
- PolicyGuard (basic)
- Session management
- All MCP tools (goto, snapshot, markdown, click, fill, tabs, status)
- Docker image
- Documentation

### What's in the paid tier

- Audit log (structured JSON)
- Content blocking (AdBlock lists)
- Rate limiting
- Cookie persistence
- Proxy support
- RBAC / SSO
- Kubernetes Helm chart
- Priority support
- Security audit

### Alternative Models (Rejected)

| Model | Why Not |
|-------|---------|
| SaaS | Competes with Browserbase, expensive, contradicts on-premise values |
| Usage-based | Hard to meter, unpredictable for users |
| Dual license (AGPL) | Scares off enterprise, hard to manage |

---

## 5. Marketing

### Channels

| Channel | Audience | Action |
|---------|----------|--------|
| **GitHub** | Developers | Open-source, good first issues, Discussions |
| **MCP ecosystem** | AI agent builders | Listing on mcp.so, Smithery, PulseMCP |
| **Hacker News** | Tech-savvy | Launch post (Show HN) |
| **Reddit** | r/MachineLearning, r/LocalLLaMA | Demo + discussion |
| **Twitter/X** | AI community | Thread with demo |
| **Discord** | Community | Support server |
| **Conferences** | Enterprise | MCP / AI agent meetup talks |

### Content Plan

| Week | Content |
|------|---------|
| 1-2 | Blog: "Why Rust + MCP for browser automation" |
| 3-4 | Demo video: Kovax in Cursor |
| 5-6 | Blog: "Policy-first browser access for AI agents" |
| 7-8 | Show HN launch |
| 9-10 | Tutorial: "Build browser agents in 10 minutes" |
| 11-12 | Case study: enterprise pilot |

### Positioning Messages

**For developers:**
> "One binary. Zero dependencies. MCP out of the box. Your agent gets web access in 30 seconds."

**For enterprise:**
> "AI agents should not have access to your private network. Kovax blocks it by default."

**For the MCP ecosystem:**
> "Native MCP browser server. Not a Python wrapper. Not the cloud. Rust."

---

## 6. Success Metrics

### Phase 0 (Weeks 1–2)

| Metric | Target |
|--------|--------|
| Unit tests | 15+ |
| Integration tests | 5+ |
| CI platforms | 3 (Linux, Windows, macOS) |
| `cargo test` pass rate | 100% |

### Phase 1 (Weeks 3–6)

| Metric | Target |
|--------|--------|
| GitHub stars | 50+ |
| GitHub forks | 10+ |
| Downloads (crates.io) | 200+ |
| Docker pulls | 100+ |
| Active users (issues/discussions) | 5+ |

### Phase 2 (Weeks 7–12)

| Metric | Target |
|--------|--------|
| GitHub stars | 200+ |
| Enterprise pilots | 3+ |
| Revenue | $1,000+ MRR |
| Contributors | 5+ |
| SDK languages | 2 (Rust, Python) |

### Phase 3 (Weeks 13–24)

| Metric | Target |
|--------|--------|
| GitHub stars | 500+ |
| Monthly active users | 100+ |
| Revenue | $5,000+ MRR |
| Contributors | 15+ |
| Backends | 3+ (CDP, Lightpanda, Firefox) |
| SDK languages | 3 (Rust, Python, TypeScript) |

---

## 7. Risks and Mitigation

| # | Risk | Probability | Impact | Mitigation |
|---|------|-------------|--------|------------|
| R1 | MCP won't become mainstream | 30% | Critical | Add HTTP transport, SDK for direct calls |
| R2 | Browser Use adds MCP + policy | 40% | High | Move fast, make the policy layer the best on the market |
| R3 | Chrome-only limitation | 60% | Medium | Lightpanda (Phase 1), Firefox (Phase 3) |
| R4 | Rust barrier from the community | 70% | Medium | Python SDK, TypeScript SDK, documentation |
| R5 | chromiumoxide unmaintained | 20% | High | Fallback to direct CDP WebSocket |
| R6 | Price competition (free alternatives) | 50% | Medium | Enterprise features (audit, RBAC, SLA) |
| R7 | Security (vulnerability in Kovax) | 15% | Critical | Security audit, fuzzing, minimal deps |

### Mitigation Strategy for R2 (Browser Use adds MCP)

1. **Speed**: Go to market in 6 weeks, not 6 months
2. **Focus**: The policy layer as the key differentiator — Browser Use won't prioritize this
3. **Rust advantage**: One binary vs Python + dependencies — a real advantage for enterprise
4. **Don't chase**: Better to ship 5 features excellently than 20 mediocly

---

## 8. Technical Debt and Limitations

### Current Technical Debt

| Problem | File | Severity | When to Fix |
|---------|------|----------|-------------|
| CDP click/fill via JS injection (not via CDP Input domain) | `src/browser/cdp.rs` | Medium | Phase 1 |
| No graceful Chrome shutdown | `src/browser/cdp.rs` | Medium | Phase 0 |
| `list_tabs()` doesn't return the real active tab | `src/browser/cdp.rs` | Low | Phase 1 |
| No timeout on navigation | `src/browser/cdp.rs` | Medium | Phase 0 |
| Stub backend not thread-safe for concurrent access | `src/browser/stub.rs` | Low | Phase 1 |
| Config not loaded from TOML | `src/main.rs` | High | Phase 0 |

### v0.2 Limitations

- Chromium only (no Firefox/Safari)
- No vision/screenshot analysis (capture only)
- No form auto-detection
- Ref system simplified (index-based, not DOM-based)
- One Chrome process per server (no pool)

---

## 9. Roadmap (Summary)

```
Phase 0: Stabilization         ██░░░░░░░░░░░░░░░░░░░░  Weeks 1–2
  ├── Integration tests
  ├── Screenshots
  ├── Config from TOML
  └── CI

Phase 1: MVP                    ░░████░░░░░░░░░░░░░░░░  Weeks 3–6
  ├── HTTP transport
  ├── Docker
  ├── Lightpanda
  ├── Python SDK
  └── Publication (crates.io, releases)

Phase 2: Enterprise             ░░░░░░░░████░░░░░░░░░░  Weeks 7–12
  ├── Audit log
  ├── Content blocking
  ├── Proxy + cookies
  ├── RBAC
  ├── Kubernetes
  └── Monetization

Phase 3: Scaling                ░░░░░░░░░░░░░░████░░░░  Weeks 13–24
  ├── Firefox backend
  ├── Plugin system
  ├── JS/TS SDK
  ├── Community
  └── Servo experiment
```

---

## 10. Next Steps (This Week)

### Week 1

- [ ] **Mon–Tue**: CDP backend integration tests (`tests/cdp_integration.rs`)
- [ ] **Wed–Thu**: Screenshots (add to `BrowserBackend` trait + CDP impl + MCP tool)
- [ ] **Fri**: Config loading from `config/default.toml`

### Week 2

- [ ] **Mon–Tue**: GitHub Actions CI (build + test + clippy on 3 OS)
- [ ] **Wed**: Chrome error handling (timeout, crash recovery)
- [ ] **Thu**: CHANGELOG.md, update README
- [ ] **Fri**: Code review, cleanup, tag v0.2.0-alpha.1

---

## Appendix A: Competitive Landscape

### Direct Competitors

| Product | Strengths | Weaknesses | Our Response |
|---------|-----------|------------|--------------|
| Browser Use | Ecosystem, stars, Python | Python deps, no policy, no native MCP | Policy + Rust + native MCP |
| Vercel agent-browser | Rust, CLI | No MCP, no policy, no sessions | MCP + policy + sessions |
| Playwright MCP | Official from Microsoft | Heavy, no policy, Python/Node | Lightweight + policy |

### Indirect Competitors

| Product | Threat | Our Response |
|---------|--------|--------------|
| Anthropic Computer Use | Built into Claude | We're for custom agents, not just Claude |
| OpenAI Operator | Cloud, vision | We're on-premise, security |
| Firecrawl | API, simple | We're interactive (click/fill), not just scraping |

### Our Moat

1. **Policy layer** — no one in the MCP browser space does it this deeply
2. **Rust binary** — one .exe, no dependencies
3. **MCP native** — not a wrapper, but a native implementation
4. **On-premise first** — enterprise-ready from day one

---

## Appendix B: Technical Dependencies

| Crate | Version | Purpose | Risk |
|-------|---------|---------|------|
| `rmcp` | 3.13 | MCP server framework | Low — active project |
| `chromiumoxide` | 0.9 | CDP client | Medium — check maintenance |
| `tokio` | 1 | Async runtime | Low — de-facto standard |
| `serde` | 1 | Serialization | Low |
| `uuid` | 1 | ID generation | Low |
| `url` | 2 | URL parsing | Low |
| `tracing` | 0.1 | Logging | Low |

### Mitigation for chromiumoxide

If `chromiumoxide` stops being maintained:
1. Fork and maintain internally
2. Migrate to direct CDP WebSocket (tungstenite + serde)
3. Alternative: `headless_chrome` crate

---

## Appendix C: Repository Structure (Target)

```
kovax-mcp/
├── src/
│   ├── main.rs              # Entry point
│   ├── lib.rs               # Public API
│   ├── config.rs            # Config loading (NEW)
│   ├── error.rs             # Error types
│   ├── audit.rs             # Audit logging (Phase 2)
│   ├── browser/
│   │   ├── mod.rs           # BrowserBackend trait
│   │   ├── stub.rs          # Stub backend
│   │   ├── cdp.rs           # CDP backend
│   │   └── lightpanda.rs    # Lightpanda backend (Phase 1)
│   ├── mcp/
│   │   ├── mod.rs
│   │   └── server.rs        # MCP tools
│   ├── policy/
│   │   ├── mod.rs           # PolicyGuard
│   │   └── content_block.rs # Content blocking (Phase 2)
│   └── session/
│       └── mod.rs           # SessionStore
├── tests/
│   ├── policy_test.rs       # Policy unit tests
│   ├── cdp_integration.rs   # CDP integration tests (NEW)
│   └── session_test.rs      # Session tests (NEW)
├── sdk/
│   ├── python/              # Python SDK (Phase 1)
│   └── typescript/          # TS SDK (Phase 3)
├── deploy/
│   ├── Dockerfile           # Docker image (Phase 1)
│   ├── docker-compose.yml   # Compose (Phase 1)
│   └── helm/                # Helm chart (Phase 2)
├── config/
│   └── default.toml
├── docs/
│   ├── architecture.md
│   ├── cdp-implementation.md
│   ├── deployment.md        # (NEW)
│   ├── security.md          # (NEW)
│   └── plan/
│       └── market-entry.md  # This document
├── .github/
│   └── workflows/
│       ├── ci.yml           # (NEW)
│       └── release.yml      # (NEW)
├── Cargo.toml
├── rust-toolchain.toml
├── CHANGELOG.md             # (NEW)
├── LICENSE
└── README.md
```

---

*Update this document as the phases progress.*