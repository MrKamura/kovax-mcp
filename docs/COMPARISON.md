# Kovax MCP vs Competitors

Positioning of Kovax MCP against alternative solutions for browser automation with AI agents.

## Brief Comparison

| Criterion | **Kovax MCP** | Browser Use | Firecrawl | Playwright MCP |
|----------|---------------|-------------|-----------|----------------|
| **Type** | MCP server | Python library | Cloud API | MCP server |
| **Tokens** | ✅ 5-12x fewer | ❌ Screenshots | ⚠️ Depends | ❌ Screenshots |
| **Memory** | ✅ 43-76% less | ❌ High | N/A (cloud) | ❌ High |
| **Security** | ✅ 6 policies | ❌ None | ⚠️ Basic | ❌ None |
| **Speed** | ✅ 1.3-1.9x | ❌ Slower | ⚠️ Network | ❌ Slower |
| **Size** | ✅ 15 MB binary | ❌ Python deps | N/A | ❌ Node.js deps |
| **MCP native** | ✅ Yes | ❌ No | ❌ No | ✅ Yes |
| **Self-hosted** | ✅ Yes | ✅ Yes | ❌ Cloud only | ✅ Yes |
| **No cloud** | ✅ Fully | ✅ Yes | ❌ No | ✅ Yes |

## Detailed Comparison

### 1. Token Efficiency

| Solution | Observation Format | Tokens/page | vs Kovax |
|---------|-------------------|-------------|----------|
| **Kovax** | A11y tree + markdown | ~500 | 1.0x (baseline) |
| Browser Use | Screenshots | ~6,000 | **12x more** |
| Firecrawl | Markdown (cloud) | ~2,000 | **4x more** |
| Playwright MCP | Screenshots + DOM | ~5,000 | **10x more** |

**Why Kovax is better:**
- A11y tree instead of screenshots — text instead of images
- Markdown extraction — even more compact
- Stable refs instead of coordinates — 7.5x savings on clicks

### 2. Memory Usage

| Solution | 1 session, 1 tab | 10 sessions | vs Kovax |
|---------|------------------|-------------|----------|
| **Kovax + Chrome** | 86 MB | 736 MB | 1.0x (baseline) |
| **Kovax + Lightpanda** | 46 MB | 436 MB | **47% less** |
| Browser Use | ~150 MB | ~1,200 MB | **74% more** |
| Playwright MCP | ~150 MB | ~1,200 MB | **74% more** |
| Firecrawl | N/A (cloud) | N/A | N/A |

**Why Kovax is better:**
- Rust binary — minimal overhead
- Lightpanda support — 16x lighter than Chrome
- Efficient session management

### 3. Security Features

| Feature | Kovax | Browser Use | Firecrawl | Playwright MCP |
|---------|-------|-------------|-----------|----------------|
| HTTPS-only | ✅ default | ❌ | ⚠️ | ❌ |
| Private/loopback/link-local blocked (literal + DNS + IPv6) | ✅ default | ❌ | ⚠️ | ❌ |
| DNS fail-closed | ✅ default | ❌ | ❌ | ❌ |
| file:// blocked | ✅ default | ❌ | ✅ | ❌ |
| Host allowlists | ⚙️ opt-in | ❌ | ⚠️ | ❌ |
| Content blocking | ⚙️ opt-in | ❌ | ⚠️ | ❌ |
| Rate limiting | ⚙️ opt-in | ❌ | ✅ | ❌ |
| Audit logging | ⚙️ opt-in | ❌ | ⚠️ | ❌ |
| Cookie persistence | ⚙️ opt-in | ⚠️ | ❌ | ⚠️ |
| JS eval gated by policy | ✅ default | ❌ | ✅ | ❌ |
| Session isolation (browser contexts) | ✅ Chrome only | ❌ | ❌ | ✅ |
| Redirect pre-request intercept | ⚠️ Post-hoc | ❌ | ❌ | ❌ |

**Total security features:**
- Kovax: **5 default + 5 opt-in** (private hosts, DNS fail-closed, file://, JS gate = default; allowlists, content block, rate limit, audit, cookies = opt-in)
- Firecrawl: 4/12 (cloud, basic)
- Browser Use: 1/12
- Playwright MCP: 1/12 (session isolation only)

**Security model (honest formulation):**
- Navigation is rejected when the host is private, loopback, or link-local (including IPv6 ULA/link-local/mapped), or when DNS fails or returns such an address.
- Chrome sessions each get a browser context and cannot touch another session's tabs.
- Custom extractors run only if `evaluate_js` is enabled.
- Redirects and script-driven navigations are checked after the request; blocking them before it is planned via CDP Fetch interception.
- Audit, rate limits, content blocking, host allowlists, and cookie persistence are in the binary and off until configured.

**Known limitations:**
- Firefox sessions are not isolated (no browser context support); `session_new` on Firefox fails rather than running without isolation.
- DNS rebinding is not prevented: Chrome resolves the name again on each navigation, not only after a redirect.
- Pre-request redirect interception (CDP `Fetch.enable`) is planned but not yet implemented.
- Remote HTTP transport has no authentication; suitable for local stdio only until auth is added.

### 4. Performance

| Operation | Kovax | Browser Use | Playwright MCP |
|----------|-------|-------------|----------------|
| Page load | 300ms | 500ms | 400ms |
| Snapshot | 50ms | 150ms (screenshot) | 100ms |
| Click | 50ms | 100ms | 80ms |
| **Workflow (goto→snapshot→click)** | **450ms** | **900ms** | **680ms** |

**Speedup:** Kovax is **1.5-2x faster**

### 5. Deployment

| Criterion | Kovax | Browser Use | Firecrawl | Playwright MCP |
|----------|-------|-------------|-----------|----------------|
| Installation | Single binary | pip install | Cloud signup | npm install |
| Dependencies | None | Python 3.10+ | Internet | Node.js 18+ |
| Binary size | 15 MB | ~50 MB | N/A | ~100 MB |
| Self-hosted | ✅ | ✅ | ❌ | ✅ |
| Offline | ✅ | ✅ | ❌ | ✅ |
| Docker | ✅ | ✅ | ❌ | ✅ |

### 6. Use Cases

| Use Case | Kovax | Browser Use | Firecrawl | Playwright MCP |
|----------|-------|-------------|-----------|----------------|
| AI agent browsing | ✅ Optimized | ✅ | ⚠️ | ✅ |
| Web scraping | ✅ | ✅ | ✅ Optimized | ✅ |
| Form automation | ✅ | ✅ | ❌ | ✅ |
| Testing | ⚠️ | ⚠️ | ❌ | ✅ Optimized |
| Enterprise | ✅ Policy-first | ❌ | ⚠️ | ❌ |
| Privacy-sensitive | ✅ Self-hosted | ✅ | ❌ Cloud | ✅ |
| High-scale | ✅ Lightpanda | ❌ | ✅ Cloud | ❌ |

## Positioning

### Kovax MCP — who is it for?

**Ideal use cases:**
1. **AI agents** — that need cheap observations (a11y tree instead of screenshots)
2. **Enterprise** — that need security policies and audit logs
3. **Privacy-sensitive** — that need self-hosted without cloud
4. **High-scale** — that need a lightweight browser (Lightpanda)
5. **MCP-first** — that need a native MCP server

### When to choose alternatives?

**Browser Use:**
- Already using Python ecosystem
- Don't need security policies
- Willing to accept slower speed and higher token costs

**Firecrawl:**
- Need a cloud scraping API
- Privacy and self-hosting are not important
- Willing to pay for convenience

**Playwright MCP:**
- Need testing (not agent browsing)
- Already using Playwright
- Don't need security policies

## Key Advantages of Kovax

### 1. Token Efficiency (5-12x)
A11y tree + markdown instead of screenshots = **5-12x cheaper** for LLM.

### 2. Memory Efficiency (43-76%)
Rust binary + Lightpanda support = **2-4x less memory**.

### 3. Security Model
Navigation rejection for private/loopback/link-local hosts, Chrome session isolation via browser contexts, policy-gated custom extractors. Audit, rate limiting, content blocking, and cookie persistence are available but off by default.

### 4. Performance (1.3-1.9x)
Optimized Rust runtime = **faster** than Node.js/Python solutions.

### 5. Zero Dependencies
Single 15 MB binary = **no need to install** Python/Node.js.

### 6. MCP Native
Built for MCP from day one = **native integration** with AI agents.

## Migration from Competitors

### From Browser Use
```python
# Before (Browser Use)
from browser_use import Agent
agent = Agent(task="...")

# After (Kovax MCP)
# Kovax works via MCP — no Python code needed
# Agent calls Kovax tools directly
```

**Migration advantages:**
- 5-12x fewer tokens
- 43-76% less memory
- Navigation rejection + Chrome session isolation

### From Playwright MCP
```javascript
// Before (Playwright MCP)
const { chromium } = require('playwright');

// After (Kovax MCP)
# Kovax works via MCP — no JS code needed
# Agent calls Kovax tools directly
```

**Migration advantages:**
- 10x fewer tokens
- 74% less memory
- 1.5x faster

### From Firecrawl
```python
# Before (Firecrawl)
import firecrawl
result = firecrawl.scrape(url)

# After (Kovax MCP)
# Kovax is self-hosted, private, with security policies
```

**Migration advantages:**
- Self-hosted (privacy)
- Navigation rejection + session isolation (Chrome)
- Not dependent on cloud

## Benchmarks

Full benchmark results see in [`benchmarks/COMPLETE_GUIDE.md`](benchmarks/COMPLETE_GUIDE.md).

**Key metrics:**
- Token efficiency: **5-12x** fewer than alternatives
- Memory: **43-76%** less than Playwright/Puppeteer
- Latency: **1.3-1.9x** faster than screenshot-based agents
- Scalability: **2x** more concurrent sessions

## Conclusion

**Kovax MCP** is:
- ✅ Most token-efficient (5-12x fewer)
- ✅ Most memory-efficient (43-76% less)
- ✅ Navigation rejection + Chrome session isolation (Firefox not isolated)
- ✅ Fastest (1.3-1.9x faster)
- ✅ Lightest (15 MB binary, zero deps)
- ✅ MCP-native (built for AI agents)

**Ideal for:** AI agents (local stdio), privacy-sensitive self-hosted deployments.

**Not ideal for:** Remote HTTP deployment (no auth yet), Firefox multi-session, cloud-first teams, testing-focused workflows.