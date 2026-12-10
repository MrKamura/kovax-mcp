# Kovax MCP — Architecture

Agent-native browser runtime. Not a human browser shell — an MCP tool surface
optimized for LLM agents: cheap observations, hard policy defaults, multi-session.

```
┌─────────────┐  MCP (stdio / later HTTP)  ┌──────────────────────────────┐
│  AI Agent   │ ─────────────────────────► │  kovax-mcp                   │
│ Cursor/LLM  │ ◄───────────────────────── │  tools + policy + sessions   │
└─────────────┘   a11y / markdown / refs   └──────────────┬───────────────┘
                                                          │
                              ┌───────────────────────────┼──────────────────┐
                              ▼                           ▼                  ▼
                         SessionStore               PolicyGuard         Extractors
                              │                           │
                              └────────────► BrowserBackend ◄───────────────┘
                                             (trait)
                                   ┌──────────┼──────────┐
                                   ▼          ▼          ▼
                                 Stub       CDP*       Servo*
                              (dev/tests) (Chromium)  (future)
```

\* CDP / Servo backends are planned; v0.1 ships Stub only.

## Crates / modules

| Module | Role |
|--------|------|
| `browser` | `BrowserBackend` trait, page model, stub backend |
| `session` | Tab + session lifecycle |
| `policy` | URL allow/deny, private net block, JS eval gate |
| `mcp` | MCP tools (`goto`, `snapshot`, `click`, …) |
| `error` | Shared error types |

## MCP tool surface (v0.1)

| Tool | Purpose |
|------|---------|
| `session_new` / `session_list` / `session_close` | Isolate agent work |
| `goto` | Navigate (policy-checked) |
| `snapshot` | Accessibility tree with stable `ref`s |
| `markdown` | Token-cheap page extract |
| `click` / `fill` | Act by `ref` (not brittle CSS) |
| `tabs` | List / focus tabs |
| `status` | Backend + policy summary |

Intentionally **no** `evaluate_js` by default.

## Design rules

1. **Observations over pixels** — a11y / markdown first; screenshots later and optional.
2. **Policy before navigate** — every URL goes through `PolicyGuard`.
3. **Backend-agnostic** — agents never see Stub vs CDP vs Servo.
4. **One binary** — `kovax-mcp` speaks MCP on stdio; host spawns it.
5. **Deterministic tools** — no LLM inside the runtime; planning stays in the agent.

## Roadmap

1. Stub backend + MCP stdio (this scaffold)
2. CDP backend (Chrome / Lightpanda)
3. Streamable HTTP transport + multi-client sessions
4. Servo embed experiment
5. Network summary / content blocking tools
