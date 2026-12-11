# Kovax MCP — Architecture

Agent-native browser runtime. Not a human browser shell — an MCP tool surface
optimized for LLM agents: cheap observations, hard policy defaults, multi-session.

```
┌─────────────┐  MCP (stdio / HTTP)     ┌──────────────────────────────┐
│  AI Agent   │ ──────────────────────► │  kovax-mcp                   │
│ Cursor/LLM  │ ◄────────────────────── │  tools + policy + sessions   │
└─────────────┘  a11y / markdown / refs └──────────────┬───────────────┘
                                                       │
                           ┌───────────────────────────┼──────────────────┐
                           ▼                           ▼                  ▼
                      SessionStore               PolicyGuard         Extractors
                           │                           │
                           └────────────► BrowserBackend ◄───────────────┘
                                          (trait)
                                ┌──────────┼──────────┬─────────┐
                                ▼          ▼          ▼         ▼
                              Stub       CDP      Firefox    Servo
                           (dev/tests) (Chromium) (BiDi)   (future)
```

## Crates / modules

| Module | Role |
|--------|------|
| `browser` | `BrowserBackend` trait, page model, stub + CDP backends |
| `session` | Tab + session lifecycle |
| `policy` | URL allow/deny, private net block, JS eval gate |
| `config` | TOML config loading, env var overrides |
| `mcp` | MCP tools (`goto`, `snapshot`, `click`, …) |
| `error` | Shared error types |

## MCP tool surface

| Tool | Purpose |
|------|---------|
| `session_new` / `session_list` / `session_close` | Isolate agent work |
| `goto` | Navigate (policy-checked) |
| `snapshot` | Accessibility tree with stable `ref`s |
| `markdown` | Token-cheap page extract |
| `click` / `fill` | Act by `ref` (not brittle CSS) |
| `screenshot` | Capture PNG of current page |
| `tabs` / `tab_focus` | List / focus tabs |
| `status` | Backend + policy summary |

Intentionally **no** `evaluate_js` by default.

## Transports

| Transport | Env var | Use case |
|-----------|---------|----------|
| **stdio** | `KOVAX_TRANSPORT=stdio` (default) | Local IDE integration (Zed, Cursor, Claude) |
| **HTTP** | `KOVAX_TRANSPORT=http` | Remote access, multi-client, Docker |

HTTP endpoint: `POST /mcp` (Streamable HTTP per MCP spec).

## Backends

| Backend | Env var | Description |
|---------|---------|-------------|
| **CDP** | `KOVAX_BACKEND=cdp` (default) | Real Chrome/Chromium via DevTools Protocol |
| **Firefox** | `KOVAX_BACKEND=firefox` | Real Firefox via WebDriver BiDi |
| **Stub** | `KOVAX_BACKEND=stub` | In-memory fake for dev/tests |
| **Servo** | — | Future embed |

CDP backend options:
- `KOVAX_HEADLESS=false` — show browser window (default: headless)
- `chrome_path` in config — explicit Chrome binary path

## Design rules

1. **Observations over pixels** — a11y / markdown first; screenshots optional.
2. **Policy before navigate** — every URL goes through `PolicyGuard`.
3. **Backend-agnostic** — agents never see Stub vs CDP vs Servo.
4. **One binary** — `kovax-mcp` speaks MCP; host spawns it.
5. **Deterministic tools** — no LLM inside the runtime; planning stays in the agent.

## Roadmap

1. ~~Stub backend + MCP stdio~~ ✅
2. ~~CDP backend (Chrome)~~ ✅
3. ~~Streamable HTTP transport~~ ✅
4. Servo embed experiment
5. Network summary / content blocking tools
6. Audit log, RBAC, proxy support