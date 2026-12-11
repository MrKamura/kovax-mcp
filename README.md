# Kovax MCP

**[mrkamura.github.io/kovax-mcp](https://mrkamura.github.io/kovax-mcp)** — Landing page & docs

Agent-native browser runtime for AI agents — exposed over [MCP](https://modelcontextprotocol.io).

Not a human Chrome replacement. Kovax gives agents **cheap observations** (a11y tree / markdown), **stable element refs**, and **hard policy defaults** (no private hosts, no `file://`, no JS eval by default).

## Status

| Layer | State |
|-------|--------|
| MCP stdio server (`rmcp`) | ✅ |
| Streamable HTTP transport | ✅ |
| Sessions / tabs / policy | ✅ |
| Stub browser backend | ✅ (dev / tests) |
| CDP (Chrome / Chromium) | ✅ |
| Firefox (WebDriver BiDi) | ⏳ unavailable (no browser context isolation) |
| Cookie persistence | ✅ |
| Audit log | ✅ |
| Rate limiting | ✅ |
| Content blocking | ✅ |
| Python SDK | ✅ |
| Docker deployment | ✅ |
| Servo embed | ⏳ later |

## Download

Pre-built binaries are attached to every [GitHub Release](https://github.com/MrKamura/kovax-mcp/releases):

| Platform | File |
|----------|------|
| **Windows** x86_64 | `kovax-mcp-windows-x86_64.exe` |
| **Linux** x86_64 | `kovax-mcp-linux-x86_64` |
| **macOS** x86_64 | `kovax-mcp-macos-x86_64` |
| **macOS** aarch64 | `kovax-mcp-macos-aarch64` |

Each binary has a `.sha256` checksum file for verification.

**Latest release:** [v0.6.0](https://github.com/MrKamura/kovax-mcp/releases/latest)

## Quick start

### Build from source

```bash
# requires Rust stable
cargo build --release
```

### Docker

```bash
docker build -t kovax-mcp .
docker run -p 3000:3000 kovax-mcp
```

## Backend selection

By default Kovax uses the **CDP** backend (real Chromium via Chrome DevTools Protocol).

**Requirements:** Chrome or Chromium must be installed on the system.

To use the stub backend (for testing without a real browser):

```bash
KOVAX_BACKEND=stub kovax-mcp
```

**Firefox backend is currently unavailable.** Session isolation requires browser contexts (`create_browser_context`), which WebDriver BiDi does not support. Selecting `KOVAX_BACKEND=firefox` will refuse to start with a clear error rather than run sessions in a shared cookie jar.

Firefox support will be restored when BiDi user contexts (`browser.createUserContext`) are implemented.

## Visual browser mode

By default Kovax runs Chrome in **headless** mode (no visible window). To show the browser:

```bash
KOVAX_HEADLESS=false kovax-mcp
```

Useful for debugging agent interactions, demos, and watching what the agent does.

## MCP client config

### Zed

Add to `%APPDATA%\zed\settings.json` (Windows) or `~/.config/zed/settings.json` (Linux/macOS):

```json
{
  "context_servers": {
    "kovax": {
      "command": "path/to/kovax-mcp",
      "env": {
        "RUST_LOG": "info"
      }
    }
  }
}
```

### Cursor / Claude Desktop

```json
{
  "mcpServers": {
    "kovax": {
      "command": "path/to/kovax-mcp"
    }
  }
}
```

See `examples/zed-settings.json` for a complete example.

## HTTP transport

For remote access or multi-client setups:

```bash
KOVAX_TRANSPORT=http KOVAX_PORT=3000 kovax-mcp
```

MCP endpoint: `http://localhost:3000/mcp`

## Tools

| Tool | What it does |
|------|----------------|
| `session_new` / `session_list` / `session_close` | Isolated browsing sessions |
| `goto` | Navigate (policy-checked, rate-limited, audited) |
| `snapshot` | Accessibility tree with `ref`s |
| `markdown` | Token-cheap page extract |
| `click` / `fill` | Act by `ref` (rate-limited, audited) |
| `screenshot` | Capture PNG of current page |
| `tabs` / `tab_focus` | Tab management |
| `extract` | Run custom extractor on current page |
| `extract_list` | List available extractors |
| `status` | Backend + policy summary |

Typical agent loop: `goto` → `snapshot` → `click`/`fill` → `markdown`.

## Comparison

| Feature | **Kovax** | Browser Use | Firecrawl | Playwright MCP |
|---------|-----------|-------------|-----------|----------------|
| Token efficiency | **5-12x fewer** | Screenshots | Cloud API | Screenshots |
| Memory usage | **43-76% less** | High | N/A | High |
| Security policies | **6 default + 6 opt-in** | None | Basic | None |
| Binary size | **15 MB** | Python deps | Cloud | Node.js deps |
| MCP native | ✅ | ❌ | ❌ | ✅ |
| Self-hosted | ✅ | ✅ | ❌ | ✅ |

**Kovax advantages:**
- 5-12x fewer tokens (a11y tree vs screenshots)
- 43-76% less memory (Rust + Lightpanda)
- 1.3-1.9x faster than screenshot-based agents
- Zero dependencies (single binary)

**Security model:**
- Navigation is rejected when the host is private, loopback, or link-local, or when DNS fails or returns such an address.
- Chrome sessions each get a browser context and cannot touch another session's tabs.
- Custom extractors run only if `evaluate_js` is enabled.
- Redirects and script-driven navigations are checked after the request; blocking them before it is planned via CDP Fetch interception.
- Audit, rate limits, content blocking, and cookie persistence are in the binary and off until configured.

**Known limitations:**
- Firefox sessions are not isolated (no browser context support); `session_new` on Firefox fails rather than running without isolation.
- DNS rebinding is not prevented: Chrome resolves the name again after a redirect is allowed.
- Pre-request redirect interception (CDP `Fetch.enable`) is planned but not yet implemented.

See [`docs/COMPARISON.md`](docs/COMPARISON.md) for detailed comparison.

## Token Efficiency

Kovax observations are **5–12x cheaper** than screenshots or raw HTML:

<!-- BENCHMARK_RESULTS_START -->
*Auto-updated by CI*

| Format | Tokens | vs Kovax a11y |
|--------|-------:|--------------:|
| Kovax a11y tree | 495 | 1.0x (baseline) |
| Kovax markdown | 138 | 0.3x |
| Raw HTML | 2,496 | 5.0x |
| Screenshot × 3 (workflow) | 6,000 | **12.1x** |
<!-- BENCHMARK_RESULTS_END -->

See [`benchmarks/README.md`](benchmarks/README.md) for full methodology and results.

## Custom Extractors

Extract structured data from pages using JavaScript. Built-in extractors:

| Extractor | Description |
|-----------|-------------|
| `links` | All links with href, text, rel |
| `forms` | All forms with input fields |
| `tables` | All tables as row arrays |
| `meta` | Page metadata (title, OG, description) |
| `headings` | All h1-h6 headings |
| `images` | All images with src, alt, dimensions |
| `scripts` | Script sources and inline count |

Define custom extractors in `config/default.toml`:

```toml
[[extractor]]
name = "prices"
description = "Extract product prices"
script = "(() => [...document.querySelectorAll('.price')].map(el => el.textContent.trim()))()"
url_pattern = "*.shop.com/*"
```

Use via MCP:
```
extract_list → see available extractors
extract(extractor="links") → run on current page
```

## Enterprise features

All enterprise features are **off by default** — enable in `config/default.toml`:

### Audit log
```toml
[audit]
path = "kovax-audit.log"   # JSON-lines, one event per action
```

### Rate limiting
```toml
[rate_limit]
enabled = true
max_navigations_per_min = 60
max_snapshots_per_min = 120
max_clicks_per_min = 120
max_fills_per_min = 60
```

### Content blocking
```toml
[content_block]
enabled = true
extra_block_domains = ["ads.example.com"]
allow_domains = ["trusted.com"]
```

### Cookie persistence
```toml
[cookies]
dir = "./cookies"   # saves login sessions per label
```

## Lightpanda (lightweight browser)

[Lightpanda](https://lightpanda.io) is a headless browser built from scratch in Zig — 16x lighter and 9x faster than Chrome. Kovax can connect to a running Lightpanda instance instead of launching Chrome:

```bash
# Start Lightpanda CDP server
lightpanda serve --host 127.0.0.1 --port 9222

# Tell Kovax to connect to it
KOVAX_CDP_URL=http://127.0.0.1:9222 kovax-mcp
```

Or in `config/default.toml`:

```toml
[backend.cdp]
connect_url = "http://127.0.0.1:9222"
```

When `connect_url` is set, Kovax skips Chrome launch and connects directly via CDP.

## Proxy support

Route all browser traffic through an HTTP or SOCKS5 proxy:

```bash
# HTTP proxy
KOVAX_PROXY=http://proxy:8080 kovax-mcp

# SOCKS5 proxy
KOVAX_PROXY=socks5://proxy:1080 kovax-mcp
```

Or in `config/default.toml`:

```toml
[backend.cdp]
proxy = "http://proxy:8080"
proxy_bypass = "localhost,127.0.0.1"
```

## Environment variables

| Variable | Default | Description |
|----------|---------|-------------|
| `KOVAX_BACKEND` | `cdp` | Browser backend: `stub` or `cdp` |
| `KOVAX_HEADLESS` | `true` | `false` to show browser window |
| `KOVAX_TRANSPORT` | `stdio` | Transport: `stdio` or `http` |
| `KOVAX_PORT` | `3000` | HTTP transport port |
| `KOVAX_BIND` | `127.0.0.1` | HTTP transport bind address (loopback by default) |
| `KOVAX_HTTP_TOKEN` | — | Bearer token for HTTP auth (required for non-loopback bind) |
| `KOVAX_PROXY` | — | Proxy URL (http/socks5) |
| `KOVAX_CDP_URL` | — | Connect to existing CDP endpoint (e.g. Lightpanda) |
| `KOVAX_CONFIG` | — | Path to config file |
| `KOVAX_AUDIT_LOG` | — | Audit log file path |
| `KOVAX_COOKIES_DIR` | — | Cookie persistence directory |
| `RUST_LOG` | `info` | Log level |

## Configuration

Config is loaded from `config/default.toml` at startup. Override with `KOVAX_CONFIG=/path/to/config.toml`.

Environment variables override config file values.

## Policy defaults

- HTTPS only (`allow_http = false`)
- Private / loopback hosts blocked
- `file://` blocked
- `evaluate_js` not exposed
- Navigation timeout: 30s
- Session / tab caps (`config/default.toml`)

## Architecture

See [`docs/architecture.md`](docs/architecture.md) and [`docs/deployment.md`](docs/deployment.md).

```
Agent ──MCP──► kovax-mcp ──► PolicyGuard ──► BrowserBackend
                 │                              │
            RateLimiter                   Stub → CDP → Servo
            AuditLog
            ContentBlocker
            CookieStore
```

## License

MIT