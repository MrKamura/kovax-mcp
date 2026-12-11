# Kovax MCP — Deployment Guide

## Quick Start (stdio)

For local use with Cursor, Claude Desktop, or Zed:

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

### Cursor

```json
{
  "mcpServers": {
    "kovax": {
      "command": "path/to/kovax-mcp"
    }
  }
}
```

### Claude Desktop

```json
{
  "mcpServers": {
    "kovax": {
      "command": "path/to/kovax-mcp"
    }
  }
}
```

## HTTP Transport

For remote access or multi-client setups:

```bash
# Local only (no auth required, binds to 127.0.0.1)
KOVAX_TRANSPORT=http KOVAX_PORT=3000 kovax-mcp

# Remote access (requires bearer token)
KOVAX_TRANSPORT=http KOVAX_BIND=0.0.0.0 KOVAX_HTTP_TOKEN=$(openssl rand -hex 32) kovax-mcp
```

MCP endpoint: `http://localhost:3000/mcp` (requires `Authorization: Bearer <token>` when bound to non-loopback)
`GET /health` means the process is up. `GET /ready` returns 503 when the shared browser handler has stopped. Neither route requires a token.

**Security:** Kovax refuses to start on a non-loopback address without `KOVAX_HTTP_TOKEN`. This prevents accidentally exposing an unauthenticated MCP endpoint.

## Docker

### Build
```bash
docker build -t kovax-mcp .
```

### Run
```bash
# Generate a token
token=$(openssl rand -hex 32)

docker run -p 3000:3000 \
  -e KOVAX_TRANSPORT=http \
  -e KOVAX_BIND=0.0.0.0 \
  -e KOVAX_HTTP_TOKEN=$token \
  kovax-mcp
```

### Docker Compose
```bash
# Set token in .env or environment
export KOVAX_HTTP_TOKEN=$(openssl rand -hex 32)
docker compose up -d
```

`docker-compose.yml` requires `KOVAX_HTTP_TOKEN` and will refuse to start without it.

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `KOVAX_BACKEND` | `cdp` | Browser backend: `stub`, `cdp`, or `firefox` |
| `KOVAX_HEADLESS` | `true` | `false` to show browser window |
| `KOVAX_TRANSPORT` | `stdio` | Transport: `stdio` or `http` |
| `KOVAX_PORT` | `3000` | HTTP transport port |
| `KOVAX_BIND` | `127.0.0.1` | HTTP bind address (loopback by default) |
| `KOVAX_HTTP_TOKEN` | — | Bearer token for HTTP auth (required for non-loopback) |
| `KOVAX_CONFIG` | — | Path to config file |
| `RUST_LOG` | `info` | Log level |

## Configuration File

Copy `config/default.toml` and modify:

```bash
KOVAX_CONFIG=/path/to/my-config.toml kovax-mcp
```

Environment variables override config file values.

## Security Notes

- By default, Kovax blocks private/loopback networks
- `file://` URLs are blocked
- JavaScript evaluation is disabled
- HTTPS only by default
- These defaults can be relaxed in config for development