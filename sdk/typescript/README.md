# Kovax TypeScript SDK

TypeScript client for the Kovax MCP browser runtime.

## Install

```bash
npm install kovax-sdk
```

Or from source:

```bash
cd sdk/typescript
npm install
npm run build
```

## Usage

```typescript
import { KovaxClient } from "kovax-sdk";

const kovax = new KovaxClient({ backend: "cdp" });
await kovax.start();

// Create a session
const session = await kovax.sessionNew({ label: "my-task" });

// Navigate
const result = await kovax.goto("https://example.com", { sessionId: session.id });
console.log(`Navigated to ${result.title}`);

// Get accessibility snapshot
const snapshot = await kovax.snapshot({ sessionId: session.id });
console.log(snapshot);

// Fill a form
await kovax.fill("e3", "hello world", { sessionId: session.id });
await kovax.click("e5", { sessionId: session.id });

// Get markdown
const md = await kovax.markdown({ sessionId: session.id });
console.log(md);

// Take a screenshot
const png = await kovax.screenshot({ sessionId: session.id });

// Clean up
await kovax.sessionClose(session.id);
await kovax.stop();
```

## API

### Constructor

```typescript
new KovaxClient(options?: {
  binaryPath?: string;  // Path to kovax-mcp binary (default: "kovax-mcp")
  backend?: "stub" | "cdp";  // Backend (default: "cdp")
  env?: Record<string, string>;  // Additional env vars
})
```

### Methods

- `start()` — Start the kovax-mcp process
- `stop()` — Stop the process
- `sessionNew(params?)` — Create a new session
- `sessionList()` — List active sessions
- `sessionClose(sessionId)` — Close a session
- `goto(url, params?)` — Navigate to URL
- `snapshot(params?)` — Get accessibility tree
- `markdown(params?)` — Get page as markdown
- `click(refId, params?)` — Click element by ref
- `fill(refId, text, params?)` — Fill textbox by ref
- `tabs(params?)` — List tabs
- `tabFocus(tabId, params?)` — Focus a tab
- `screenshot(params?)` — Capture PNG screenshot
- `status()` — Get server status

## Requirements

- Node.js 18+
- `kovax-mcp` binary in PATH (or specify `binaryPath`)
- For CDP backend: Chrome/Chromium installed