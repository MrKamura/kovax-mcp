#!/usr/bin/env python3
"""Production HTTP smoke checks for kovax-mcp.

Covers the release gate that cannot run without a browser and a linker:

- non-loopback bind without a token refuses to start
- Firefox backend refuses to start
- GET /health and GET /ready return 200 without a token
- POST /mcp without a bearer token is rejected
- goto https://127.0.0.1 is rejected by policy
- two Chrome sessions do not share tabs or cookies
"""

from __future__ import annotations

import argparse
import json
import os
import subprocess
import sys
import tempfile
import time
import urllib.error
import urllib.request

PROTOCOL = "2025-03-26"


class SmokeFailure(Exception):
    pass


def fail(message: str) -> None:
    raise SmokeFailure(message)


def http_request(
    url: str,
    method: str = "GET",
    body: bytes | None = None,
    headers: dict[str, str] | None = None,
    timeout: float = 60,
) -> tuple[int, dict[str, str], str]:
    request = urllib.request.Request(url, data=body, headers=headers or {}, method=method)
    try:
        with urllib.request.urlopen(request, timeout=timeout) as response:
            payload = response.read().decode("utf-8", errors="replace")
            header_map = {key.lower(): value for key, value in response.headers.items()}
            return response.status, header_map, payload
    except urllib.error.HTTPError as error:
        payload = error.read().decode("utf-8", errors="replace")
        header_map = {key.lower(): value for key, value in error.headers.items()}
        return error.code, header_map, payload


def parse_mcp_body(payload: str) -> dict:
    stripped = payload.strip()
    if not stripped:
        fail("empty MCP response")
    if stripped.startswith("{") or stripped.startswith("["):
        return json.loads(stripped)
    messages = []
    for line in stripped.splitlines():
        if line.startswith("data:"):
            data = line[len("data:") :].strip()
            if data and data != "[DONE]":
                messages.append(json.loads(data))
    if not messages:
        fail(f"unrecognized MCP response: {stripped[:400]}")
    return messages[-1]


def expect_exit(binary: str, env: dict[str, str], needle: str, label: str) -> None:
    completed = subprocess.run(
        [binary],
        env=env,
        capture_output=True,
        text=True,
        timeout=30,
    )
    output = (completed.stderr or "") + (completed.stdout or "")
    if completed.returncode == 0 or needle not in output:
        fail(f"{label} did not refuse startup.\n{output}")
    print(f"ok: {label}")


class Server:
    def __init__(self, binary: str, env: dict[str, str], base: str) -> None:
        self.base = base
        self.log = tempfile.NamedTemporaryFile(prefix="kovax-smoke-", suffix=".log", delete=False)
        self.log.close()
        self.log_handle = open(self.log.name, "w", encoding="utf-8")
        self.proc = subprocess.Popen(
            [binary],
            env=env,
            stdout=subprocess.DEVNULL,
            stderr=self.log_handle,
            text=True,
        )
        self._wait_until_ready()

    def _read_log(self) -> str:
        try:
            with open(self.log.name, encoding="utf-8", errors="replace") as handle:
                return handle.read()
        except OSError:
            return ""

    def _wait_until_ready(self) -> None:
        deadline = time.time() + 90
        last_error = "server did not open /health"
        while time.time() < deadline:
            if self.proc.poll() is not None:
                self.log_handle.close()
                fail(f"server exited early ({self.proc.returncode}): {self._read_log()}")
            try:
                status, _, body = http_request(f"{self.base}/health", timeout=2)
                if status == 200 and "ok" in body:
                    return
                last_error = f"status {status} body {body!r}"
            except Exception as error:  # noqa: BLE001 - startup probe
                last_error = str(error)
            time.sleep(0.5)
        self.stop()
        fail(last_error)

    def stop(self) -> str:
        if self.proc.poll() is None:
            self.proc.terminate()
            try:
                self.proc.wait(timeout=10)
            except subprocess.TimeoutExpired:
                self.proc.kill()
                self.proc.wait(timeout=5)
        self.log_handle.close()
        return self._read_log()


class Mcp:
    def __init__(self, base: str, token: str) -> None:
        self.url = f"{base}/mcp"
        self.token = token
        self.session_id: str | None = None
        self.next_id = 1

    def _headers(self) -> dict[str, str]:
        headers = {
            "content-type": "application/json",
            "accept": "application/json, text/event-stream",
            "authorization": f"Bearer {self.token}",
        }
        if self.session_id:
            headers["mcp-session-id"] = self.session_id
        return headers

    def post(self, message: dict) -> tuple[int, dict[str, str], dict | None]:
        status, headers, payload = http_request(
            self.url,
            method="POST",
            body=json.dumps(message).encode(),
            headers=self._headers(),
            timeout=90,
        )
        parsed = parse_mcp_body(payload) if payload.strip() else None
        return status, headers, parsed

    def initialize(self) -> None:
        status, headers, message = self.post(
            {
                "jsonrpc": "2.0",
                "id": self.next_id,
                "method": "initialize",
                "params": {
                    "protocolVersion": PROTOCOL,
                    "capabilities": {},
                    "clientInfo": {"name": "kovax-http-smoke", "version": "0"},
                },
            }
        )
        self.next_id += 1
        if status != 200 or not message or "result" not in message:
            fail(f"initialize failed: {status} {message}")
        self.session_id = headers.get("mcp-session-id")
        if not self.session_id:
            fail("initialize did not return mcp-session-id")
        note_status, _, _ = self.post(
            {"jsonrpc": "2.0", "method": "notifications/initialized"}
        )
        if note_status not in (200, 202):
            fail(f"initialized notification returned {note_status}")

    def call_tool(self, name: str, arguments: dict) -> dict:
        status, _, message = self.post(
            {
                "jsonrpc": "2.0",
                "id": self.next_id,
                "method": "tools/call",
                "params": {"name": name, "arguments": arguments},
            }
        )
        self.next_id += 1
        if status != 200 or not message or "result" not in message:
            fail(f"{name} failed: {status} {message}")
        return message["result"]


def tool_text(result: dict) -> str:
    parts = []
    for block in result.get("content") or []:
        if isinstance(block, dict) and block.get("type") == "text":
            parts.append(block.get("text") or "")
    return "\n".join(parts)


def tool_json(result: dict) -> dict:
    return json.loads(tool_text(result))


def assert_tool_ok(result: dict, label: str) -> str:
    if result.get("isError"):
        fail(f"{label} returned an error: {tool_text(result)}")
    return tool_text(result)


def assert_tool_denied(result: dict, label: str, needle: str) -> None:
    text = tool_text(result)
    if not result.get("isError") or needle not in text.lower():
        fail(f"{label} was not denied ({needle!r}): {text}")


def check_http_surface(base: str, token: str) -> None:
    health, _, health_body = http_request(f"{base}/health")
    ready, _, ready_body = http_request(f"{base}/ready")
    if health != 200 or "ok" not in health_body:
        fail(f"/health returned {health} {health_body!r}")
    if ready != 200 or "ok" not in ready_body:
        fail(f"/ready returned {ready} {ready_body!r}")
    print("ok: /health and /ready")

    denied, _, denied_body = http_request(
        f"{base}/mcp",
        method="POST",
        body=b"{}",
        headers={"content-type": "application/json"},
    )
    if denied != 401:
        fail(f"unauthenticated /mcp returned {denied}: {denied_body}")
    print("ok: /mcp without a token is rejected")

    wrong, _, _ = http_request(
        f"{base}/mcp",
        method="POST",
        body=b"{}",
        headers={
            "content-type": "application/json",
            "authorization": "Bearer wrong-token",
        },
    )
    if wrong != 401:
        fail(f"wrong token returned {wrong}")
    print("ok: wrong bearer token is rejected")


def check_sessions(mcp: Mcp) -> None:
    session_a = tool_json(mcp.call_tool("session_new", {"label": "alpha"}))["id"]
    session_b = tool_json(mcp.call_tool("session_new", {"label": "beta"}))["id"]
    tabs_a = tool_json(mcp.call_tool("tabs", {"session_id": session_a}))["tabs"]
    tabs_b = tool_json(mcp.call_tool("tabs", {"session_id": session_b}))["tabs"]
    ids_a = {tab["id"] for tab in tabs_a}
    ids_b = {tab["id"] for tab in tabs_b}
    if not ids_a or not ids_b or ids_a & ids_b:
        fail(f"sessions share tabs: {ids_a} {ids_b}")
    stolen = next(iter(ids_a))
    focus = mcp.call_tool("tab_focus", {"session_id": session_b, "tab_id": stolen})
    assert_tool_denied(focus, "cross-session tab_focus", "not found")
    print("ok: sessions cannot see each other's tabs")

    private = mcp.call_tool(
        "goto",
        {"session_id": session_a, "url": "https://127.0.0.1/"},
    )
    assert_tool_denied(private, "goto 127.0.0.1", "private")
    print("ok: https://127.0.0.1 is rejected")

    set_url = "https://postman-echo.com/cookies/set?sid=alpha-session"
    read_url = "https://postman-echo.com/cookies"
    assert_tool_ok(
        mcp.call_tool("goto", {"session_id": session_a, "url": set_url}),
        "set cookie",
    )
    # A second navigation: /cookies echoes only what the browser stored and sent.
    assert_tool_ok(
        mcp.call_tool("goto", {"session_id": session_a, "url": read_url}),
        "read own cookies",
    )
    own_page = assert_tool_ok(
        mcp.call_tool("markdown", {"session_id": session_a}),
        "markdown own cookies",
    )
    if "alpha-session" not in own_page:
        fail(f"session A did not keep its cookie:\n{own_page}")
    assert_tool_ok(
        mcp.call_tool("goto", {"session_id": session_b, "url": read_url}),
        "read other cookies",
    )
    other_page = assert_tool_ok(
        mcp.call_tool("markdown", {"session_id": session_b}),
        "markdown other cookies",
    )
    if "alpha-session" in other_page:
        fail(f"session B saw session A's cookie:\n{other_page}")
    print("ok: cookie jars are isolated")


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("--binary", required=True)
    parser.add_argument("--port", type=int, default=8765)
    args = parser.parse_args()

    binary = os.path.abspath(args.binary)
    base_env = os.environ.copy()
    base_env["RUST_LOG"] = "info"

    expect_exit(
        binary,
        {**base_env, "KOVAX_BACKEND": "firefox", "KOVAX_TRANSPORT": "stdio"},
        "Firefox backend is not available",
        "firefox backend",
    )
    expect_exit(
        binary,
        {
            **base_env,
            "KOVAX_BACKEND": "stub",
            "KOVAX_TRANSPORT": "http",
            "KOVAX_BIND": "0.0.0.0",
            "KOVAX_PORT": str(args.port),
        },
        "KOVAX_HTTP_TOKEN",
        "non-loopback bind without a token",
    )

    token = "smoke-token"
    base = f"http://127.0.0.1:{args.port}"
    server = Server(
        binary,
        {
            **base_env,
            "KOVAX_BACKEND": "cdp",
            "KOVAX_TRANSPORT": "http",
            "KOVAX_BIND": "127.0.0.1",
            "KOVAX_PORT": str(args.port),
            "KOVAX_HTTP_TOKEN": token,
            "KOVAX_HEADLESS": "true",
        },
        base,
    )
    try:
        check_http_surface(base, token)
        mcp = Mcp(base, token)
        mcp.initialize()
        check_sessions(mcp)
    finally:
        stderr = server.stop()
        if stderr.strip():
            print("--- server log ---")
            print(stderr[-4000:])
    print("smoke checks passed")
    return 0


if __name__ == "__main__":
    try:
        raise SystemExit(main())
    except SmokeFailure as error:
        print(f"FAIL: {error}", file=sys.stderr)
        raise SystemExit(1)
    except Exception as error:  # noqa: BLE001 - surface the smoke failure
        print(f"FAIL: {error}", file=sys.stderr)
        raise SystemExit(1)
