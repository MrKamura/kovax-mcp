# Kovax MCP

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
| Python SDK | ✅ |
| Docker deployment | ✅ |
| Servo embed | ⏳ later |

## Quick start

### Option 1: Download pre-built binary (recommended)

1. Go to [Releases](https://github.com/MrKamura/kovax-mcp/releases) or [Actions](https://github.com/MrKamura/kovax-mcp/actions)
2. Download the binary for your OS
3. Extract and add to your PATH

Or use the download script:
```bash
./scripts/download-ci-build.sh
```

### Option 2: Build from source

```bash
# requires Rust stable
cargo build --release
cargo test
```

### Option 3: Docker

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
| `goto` | Navigate (policy-checked) |
| `snapshot` | Accessibility tree with `ref`s |
| `markdown` | Token-cheap page extract |
| `click` / `fill` | Act by `ref` |
| `screenshot` | Capture PNG of current page |
| `tabs` / `tab_focus` | Tab management |
| `status` | Backend + policy summary |

Typical agent loop: `goto` → `snapshot` → `click`/`fill` → `markdown`.

## Environment variables

| Variable | Default | Description |
|----------|---------|-------------|
| `KOVAX_BACKEND` | `cdp` | Browser backend: `stub` or `cdp` |
| `KOVAX_HEADLESS` | `true` | `false` to show browser window |
| `KOVAX_TRANSPORT` | `stdio` | Transport: `stdio` or `http` |
| `KOVAX_PORT` | `3000` | HTTP transport port |
| `KOVAX_BIND` | `0.0.0.0` | HTTP transport bind address |
| `KOVAX_CONFIG` | — | Path to config file |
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
                                   │              │
                              SessionStore    Stub → CDP → Servo
```

## License

MIT