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
KOVAX_TRANSPORT=http KOVAX_PORT=3000 kovax-mcp
```

MCP endpoint: `http://localhost:3000/mcp`

## Docker

### Build
```bash
docker build -t kovax-mcp .
```

### Run
```bash
docker run -p 3000:3000 kovax-mcp
```

### Docker Compose
```bash
docker compose up -d
```

## Environment Variables

| Variable | Default | Description |
|----------|---------|-------------|
| `KOVAX_BACKEND` | `cdp` | Browser backend: `stub` or `cdp` |
| `KOVAX_HEADLESS` | `true` | `false` to show browser window |
| `KOVAX_TRANSPORT` | `stdio` | Transport: `stdio` or `http` |
| `KOVAX_PORT` | `3000` | HTTP transport port |
| `KOVAX_BIND` | `0.0.0.0` | HTTP transport bind address |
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