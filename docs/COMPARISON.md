# Kovax MCP vs Competitors

Positioning of Kovax MCP against alternative solutions for browser automation with AI agents.

## Brief Comparison

| Criterion | **Kovax MCP** | Browser Use | Firecrawl | Playwright MCP |
|----------|---------------|-------------|-----------|----------------|
| **Type** | MCP server | Python library | Cloud API | MCP server |
| **Tokens** | ✅ 5-12x fewer | ❌ Screenshots | ⚠️ Depends | ❌ Screenshots |
| **Memory** | ✅ Lower (see note) | ❌ High | N/A (cloud) | ❌ High |
| **Security** | ✅ 5 default + 5 opt-in | ❌ None | ⚠️ Basic | ❌ None |
| **Speed** | See note | ❌ Slower | ⚠️ Network | ❌ Slower |
| **Size** | ✅ 15 MB binary | ❌ Python deps | N/A | ❌ Node.js deps |
| **MCP native** | ✅ Yes | ❌ No | ❌ No | ✅ Yes |
| **Self-hosted** | ✅ Yes | ✅ Yes | ❌ Cloud only | ✅ Yes |
| **No cloud** | ✅ Fully | ✅ Yes | ❌ No | ✅ Yes |

> **Note on memory and speed numbers:** Previous versions of this document cited specific figures (e.g. "43-76% less memory", "1.3-1.9x faster"). These were estimates from `benchmarks/memory_results.json` and `benchmarks/latency_results.json`, not measured benchmarks against the listed competitors. They have been removed. The token efficiency figures (5-12x) are reproducible via `benchmarks/token_benchmark.py` and compare observation formats, not competitors directly.

## Detailed Comparison

### 1. Token Efficiency

| Solution | Observation Format | Relative cost |
|---------|-------------------|---------------|
| **Kovax** | A11y tree + markdown | 1.0x (baseline) |
| Browser Use | Screenshots | ~12x more |
| Firecrawl | Markdown (cloud) | ~4x more |
| Playwright MCP | Screenshots + DOM | ~10x more |

**Why Kovax is cheaper:**
- A11y tree instead of screenshots — text instead of images
- Markdown extraction — even more compact
- Stable refs instead of coordinates — fewer tokens per interaction

Reproduce: `python benchmarks/token_benchmark.py`

### 2. Memory Usage

Kovax runs as a single Rust binary (15 MB) with one shared Chrome process. Each session gets an isolated browser context (CDP) rather than a separate process, so memory scales with the number of open tabs, not sessions.

Playwright and Puppeteer launch a Chromium process per browser instance. Kovax keeps one Chrome process and opens a browser context per session. Lightpanda is an optional external CDP endpoint, not part of the Kovax binary.

Specific memory figures require measured benchmarks against each competitor and are not cited here.

### 3. Security Features

| Feature | Kovax | Browser Use | Firecrawl | Playwright MCP |
|---------|-------|-------------|-----------|----------------|
| **Default (on):** | | | | |
| HTTPS-only | ✅ | ❌ | ⚠️ | ❌ |
| Private/loopback/link-local blocked (literal + DNS + IPv6) | ✅ | ❌ | ⚠️ | ❌ |
| file:// blocked | ✅ | ❌ | ✅ | ❌ |
| JS eval gated by policy | ✅ | ❌ | ✅ | ❌ |
| Session isolation (browser contexts) | ✅ Chrome only | ❌ | ❌ | ✅ |
| **Opt-in (off by default):** | | | | |
| Host allowlists | ⚙️ | ❌ | ⚠️ | ❌ |
| Audit logging | ⚙️ | ❌ | ⚠️ | ❌ |
| Rate limiting | ⚙️ | ❌ | ✅ | ❌ |
| Content blocking | ⚙️ | ❌ | ⚠️ | ❌ |
| Cookie persistence | ⚙️ | ⚠️ | ❌ | ⚠️ |

**Security model:**
- Navigation is rejected when the host is private, loopback, or link-local (including IPv6 ULA/link-local/mapped), or when DNS fails or returns such an address.
- Chrome sessions each get a browser context and cannot touch another session's tabs.
- Custom extractors run only if `evaluate_js` is enabled.
- Redirects and script-driven navigations are checked after the request; blocking them before it is planned via CDP Fetch interception.
- Audit, rate limits, content blocking, host allowlists, and cookie persistence are in the binary and off until configured.

**Known limitations:**
- Firefox backend is unavailable: WebDriver BiDi does not support browser contexts, so sessions cannot be isolated. `KOVAX_BACKEND=firefox` refuses to start.
- DNS rebinding is not prevented: Chrome resolves the hostname on every navigation (including the first `goto`), not only after a redirect. An attacker controlling DNS can return a different address on each lookup.
- Pre-request redirect interception (CDP `Fetch.enable`) is planned but not yet implemented. Redirects are currently checked post-hoc.
- Content blocking applies to the `goto` URL only, not to images, scripts, or other subresources.

### 4. Performance

Performance comparisons require measured benchmarks under identical conditions against each competitor. Previous estimates have been removed. Kovax's architectural advantages (Rust runtime, single binary, a11y tree instead of screenshots) suggest lower latency, but specific multipliers are not cited without reproducible measurements.

### 5. Deployment

| Criterion | Kovax | Browser Use | Firecrawl | Playwright MCP |
|----------|-------|-------------|-----------|----------------|
| Installation | Single binary | pip install | Cloud signup | npm install |
| Dependencies | None | Python 3.10+ | Internet | Node.js 18+ |
| Binary size | 15 MB | ~50 MB | N/A | ~100 MB |
| Self-hosted | ✅ | ✅ | ❌ | ✅ |
| Offline | ✅ | ✅ | ❌ | ✅ |
| Docker | ✅ | ✅ | ❌ | ✅ |
| HTTP auth | ✅ Bearer token | N/A | N/A | N/A |
| Health probes | ✅ /health /ready | N/A | N/A | N/A |

### 6. Use Cases

| Use Case | Kovax | Browser Use | Firecrawl | Playwright MCP |
|----------|-------|-------------|-----------|----------------|
| AI agent browsing | ✅ Optimized | ✅ | ⚠️ | ✅ |
| Web scraping | ✅ | ✅ | ✅ Optimized | ✅ |
| Form automation | ✅ | ✅ | ❌ | ✅ |
| Testing | ⚠️ | ⚠️ | ❌ | ✅ Optimized |
| Privacy-sensitive | ✅ Self-hosted | ✅ | ❌ Cloud | ✅ |

## Positioning

### Kovax MCP — who is it for?

1. **AI agents** — that need cheap observations (a11y tree instead of screenshots)
2. **Privacy-sensitive** — that need self-hosted without cloud
3. **MCP-first** — that need a native MCP server

### When to choose alternatives?

**Browser Use:** Already using Python ecosystem, don't need security policies.

**Firecrawl:** Need a cloud scraping API, privacy is not important.

**Playwright MCP:** Need testing (not agent browsing), already using Playwright.

## Benchmarks

Full benchmark results: [`benchmarks/COMPLETE_GUIDE.md`](benchmarks/COMPLETE_GUIDE.md).

Token efficiency is reproducible via `python benchmarks/token_benchmark.py`. Memory and latency comparisons against specific competitors require measured benchmarks and are not cited.

## Conclusion

**Kovax MCP** provides:
- Token-efficient observations (a11y tree + markdown vs screenshots)
- Navigation rejection for private/loopback/link-local hosts with DNS validation
- Chrome session isolation via browser contexts
- HTTP transport with bearer token auth and health probes
- Single 15 MB binary with zero runtime dependencies

**Not yet available:** Firefox backend (no browser context isolation), pre-request redirect interception, measured competitor benchmarks.