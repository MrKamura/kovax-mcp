# Kovax MCP

![Kovax MCP 1.0 — agent, transport, policy, one Chrome](./docs-site/cover.jpg)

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
| Cookie persistence | ✅ shipped, off until configured |
| Audit log | ✅ shipped, off until configured |
| Rate limiting | ✅ shipped, off until configured |
| Content blocking | ✅ shipped, off until configured |
| Python SDK | ✅ |
| Docker deployment | ✅ |
| Servo embed | ⏳ later |

## Download

Pre-built binaries are attached to every [GitHub Release](https://github.com/MrKamura/kovax-mcp/releases):

| Platform | File |
|----------|------|
| **Windows** x86_64 | `kovax-mcp-1.0.0-windows-x86_64.exe` |
| **Linux** x86_64 | `kovax-mcp-1.0.0-linux-x86_64` |
| **macOS** x86_64 | `kovax-mcp-1.0.0-macos-x86_64` |
| **macOS** aarch64 | `kovax-mcp-1.0.0-macos-aarch64` |

The version in the filename matches the release tag. Each binary has a `.sha256` checksum file next to it.

**Version:** [`1.0.0`](https://github.com/MrKamura/kovax-mcp/releases/tag/v1.0.0)

## Quick start

### Build from source

```bash
# requires Rust stable
cargo build --release
```

### Docker

```bash
docker build -t kovax-mcp .
# The image binds 0.0.0.0 and refuses to start without a token.
token=$(openssl rand -hex 32)
docker run -p 3000:3000 -e KOVAX_HTTP_TOKEN=$token kovax-mcp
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
# Loopback, no token required
KOVAX_TRANSPORT=http KOVAX_PORT=3000 kovax-mcp

# Any other bind address refuses to start unless a bearer token is set
KOVAX_TRANSPORT=http KOVAX_BIND=0.0.0.0 KOVAX_HTTP_TOKEN=$(openssl rand -hex 32) kovax-mcp
```

MCP endpoint: `http://localhost:3000/mcp`

`GET /health` means the process is up. `GET /ready` returns 200 only while the shared browser handler is still running, and 503 after it stops. Neither route requires a token.

## Tools

| Tool | What it does |
|------|----------------|
| `session_new` / `session_list` / `session_close` | A browser context per session. A label reloads saved cookies when persistence is on. |
| `goto` | Navigate the active tab after the policy check |
| `snapshot` | Accessibility tree with `ref`s |
| `markdown` | Shorter text of the current page |
| `click` / `fill` | Act on a `ref` from the last snapshot |
| `screenshot` | PNG of the current page |
| `tabs` / `tab_focus` | Tabs in this session only. Another session's id is rejected. |
| `extract` | A built-in extractor, or a custom one if `evaluate_js` is enabled |
| `extract_list` | Names the extractors the server will run |
| `status` | Backend and the policy that is actually in effect |

Typical agent loop: `goto` → `snapshot` → `click`/`fill` → `markdown`.

## Comparison

Memory and speed multiples against other products are not claimed here. Those older figures were estimates.

| | **Kovax** | Browser Use | Firecrawl | Playwright MCP |
|---|---------|-------------|-----------|----------------|
| Shape | Local MCP binary | Python library | Cloud API | MCP server |
| Observations | A11y tree and markdown | Screenshots | Cloud extract | Screenshots |
| Policy on navigation | On by default | No | Basic filters | No |
| Runs on your machine | Yes | Yes | No | Yes |

**Kovax advantages:**
- Observations are an accessibility tree or markdown. Token counts versus raw HTML and a screenshot workflow are in the table below. Reproduce with `python benchmarks/token_benchmark.py`.
- One shared Chrome process, with a browser context per session.
- The binary has no Python or Node runtime. Chrome or Chromium must be installed for the CDP backend.

**Security model:**
- Navigation is rejected when the host is private, loopback, or link-local, or when DNS fails or returns such an address.
- Chrome sessions each get a browser context and cannot touch another session's tabs.
- Custom extractors run only if `evaluate_js` is enabled.
- Redirects and script-driven navigations are checked after the request; blocking them before it is planned via CDP Fetch interception.
- Host allowlists, audit, rate limits, content blocking, and cookie persistence are in the binary and off until configured.

**Known limitations:**
- `KOVAX_BACKEND=firefox` refuses to start. WebDriver BiDi has no browser-context isolation, so Kovax does not open a shared cookie jar instead.
- DNS rebinding is not prevented. Chrome resolves the hostname again on every navigation, including the first `goto`.
- Pre-request interception (`Fetch.enable`) is not implemented. A redirect or a click can reach a private host before the policy check runs.
- Content blocking applies to the `goto` URL only, not to subresources.

See [`docs/COMPARISON.md`](docs/COMPARISON.md) for detailed comparison.

## How big an observation is

Same page, different formats. This is the token benchmark, not a latency comparison with another agent framework.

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

[Lightpanda](https://lightpanda.io) is a separate headless browser. Kovax can connect to a running Lightpanda instance instead of launching Chrome:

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

On before you edit a config file:

- HTTPS only (`allow_http = false`)
- Private, loopback, and link-local hosts blocked, including after DNS. A failed lookup is a denial.
- `file://` blocked
- `evaluate_js` off. A custom extractor cannot skip that gate by reusing a built-in name.
- One Chrome browser context per session
- Navigation timeout: 30s
- Session / tab caps (`config/default.toml`)

Host allowlists, audit, rate limits, content blocking, and cookie persistence stay off until configured.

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

Author [MrKamura](https://github.com/MrKamura/kovax-mcp/commits?author=MrKamura)