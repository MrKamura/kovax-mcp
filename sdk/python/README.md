# Kovax Python SDK

Python client for the Kovax MCP browser runtime.

## Install

```bash
pip install -e sdk/python/
```

## Usage

```python
import asyncio
from kovax_sdk import KovaxClient

async def main():
    async with KovaxClient(backend="cdp") as kovax:
        # Create a session
        session = await kovax.session_new(label="my-task")
        sid = session["id"]
        
        # Navigate
        result = await kovax.goto("https://example.com", session_id=sid)
        print(f"Navigated to {result['url']}: {result['title']}")
        
        # Get accessibility snapshot
        snap = await kovax.snapshot(session_id=sid)
        print(snap)
        
        # Get markdown
        md = await kovax.markdown(session_id=sid)
        print(md)

asyncio.run(main())
```

## Requirements

- Python 3.10+
- `kovax-mcp` binary in PATH (or specify `binary_path`)
- For CDP backend: Chrome/Chromium installed