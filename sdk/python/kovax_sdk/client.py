"""Kovax MCP Python SDK — spawn kovax-mcp and call its tools."""

import asyncio
import json
import subprocess
from typing import Any, Optional


class KovaxClient:
    """Client for Kovax MCP browser runtime.
    
    Spawns a kovax-mcp process and communicates via MCP stdio transport.
    
    Usage:
        async with KovaxClient() as kovax:
            await kovax.goto("https://example.com")
            snap = await kovax.snapshot()
            print(snap)
    """

    def __init__(
        self,
        binary_path: str = "kovax-mcp",
        backend: str = "stub",
        env: Optional[dict[str, str]] = None,
    ):
        self._binary = binary_path
        self._backend = backend
        self._env = env or {}
        self._process: Optional[subprocess.Popen] = None
        self._request_id = 0

    async def start(self):
        """Start the kovax-mcp process."""
        import os
        env = os.environ.copy()
        env["KOVAX_BACKEND"] = self._backend
        env.update(self._env)
        
        self._process = subprocess.Popen(
            [self._binary],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            stderr=subprocess.PIPE,
            env=env,
        )
        # Initialize MCP
        await self._initialize()

    async def stop(self):
        """Stop the kovax-mcp process."""
        if self._process:
            self._process.stdin.close()
            self._process.wait(timeout=5)
            self._process = None

    async def __aenter__(self):
        await self.start()
        return self

    async def __aexit__(self, *args):
        await self.stop()

    async def _send(self, message: dict) -> dict:
        """Send a JSON-RPC message and read the response."""
        if not self._process or not self._process.stdin or not self._process.stdout:
            raise RuntimeError("Not connected. Call start() first.")
        
        data = json.dumps(message)
        content = f"Content-Length: {len(data)}\r\n\r\n{data}"
        self._process.stdin.write(content.encode())
        self._process.stdin.flush()
        
        return await self._read_response()

    async def _read_response(self) -> dict:
        """Read a JSON-RPC response from stdout."""
        if not self._process or not self._process.stdout:
            raise RuntimeError("Not connected.")
        
        # Read headers
        headers = {}
        while True:
            line = self._process.stdout.readline().decode().strip()
            if not line:
                break
            if ":" in line:
                key, value = line.split(":", 1)
                headers[key.strip()] = value.strip()
        
        content_length = int(headers.get("Content-Length", 0))
        if content_length == 0:
            raise RuntimeError("No Content-Length header")
        
        body = self._process.stdout.read(content_length).decode()
        return json.loads(body)

    async def _initialize(self):
        """Send MCP initialize request."""
        self._request_id += 1
        await self._send({
            "jsonrpc": "2.0",
            "id": self._request_id,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": {"name": "kovax-sdk", "version": "0.1.0"},
            },
        })
        # Send initialized notification
        await self._send({
            "jsonrpc": "2.0",
            "method": "notifications/initialized",
        })

    async def _call_tool(self, name: str, arguments: dict) -> Any:
        """Call an MCP tool and return the result."""
        self._request_id += 1
        response = await self._send({
            "jsonrpc": "2.0",
            "id": self._request_id,
            "method": "tools/call",
            "params": {"name": name, "arguments": arguments},
        })
        
        result = response.get("result", {})
        content = result.get("content", [])
        
        # Return text content
        for block in content:
            if block.get("type") == "text":
                text = block.get("text", "")
                try:
                    return json.loads(text)
                except (json.JSONDecodeError, ValueError):
                    return text
        return result

    # --- High-level tools ---

    async def session_new(self, label: Optional[str] = None) -> dict:
        args = {}
        if label:
            args["label"] = label
        return await self._call_tool("session_new", args)

    async def session_list(self) -> list:
        return await self._call_tool("session_list", {})

    async def session_close(self, session_id: str) -> str:
        return await self._call_tool("session_close", {"session_id": session_id})

    async def goto(self, url: str, session_id: Optional[str] = None) -> dict:
        args = {"url": url}
        if session_id:
            args["session_id"] = session_id
        return await self._call_tool("goto", args)

    async def snapshot(self, session_id: Optional[str] = None, format: str = "a11y") -> str:
        args = {"format": format}
        if session_id:
            args["session_id"] = session_id
        return await self._call_tool("snapshot", args)

    async def markdown(self, session_id: Optional[str] = None) -> str:
        args = {}
        if session_id:
            args["session_id"] = session_id
        return await self._call_tool("markdown", args)

    async def click(self, ref_id: str, session_id: Optional[str] = None) -> str:
        args = {"ref_id": ref_id}
        if session_id:
            args["session_id"] = session_id
        return await self._call_tool("click", args)

    async def fill(self, ref_id: str, text: str, session_id: Optional[str] = None) -> str:
        args = {"ref_id": ref_id, "text": text}
        if session_id:
            args["session_id"] = session_id
        return await self._call_tool("fill", args)

    async def tabs(self, session_id: Optional[str] = None) -> dict:
        args = {}
        if session_id:
            args["session_id"] = session_id
        return await self._call_tool("tabs", args)

    async def status(self) -> dict:
        return await self._call_tool("status", {})