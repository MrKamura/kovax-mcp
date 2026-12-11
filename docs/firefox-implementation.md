# Firefox Backend Implementation

## Overview

Firefox backend for Kovax MCP using the `thirtyfour` crate with WebDriver BiDi support. This enables Kovax to drive real Firefox instances through the WebDriver BiDi protocol.

## Implementation Details

### Dependencies

Added to `Cargo.toml`:
```toml
thirtyfour = { version = "0.38", default-features = false, features = ["bidi", "reqwest", "rustls"] }
```

### New Module: `src/browser/firefox.rs`

Complete Firefox backend implementation with:

**Configuration (`FirefoxConfig`)**:
- `firefox_path`: Optional path to Firefox executable (auto-detect if None)
- `headless`: Launch mode (default: true for agent use)
- `navigation_timeout_ms`: Navigation timeout (default: 30s)
- `proxy`: Optional proxy server URL (HTTP or SOCKS5)

**Backend (`FirefoxBbackend`)**:
- Connects to geckodriver (assumes it's running on `http://localhost:4444`)
- Manages multiple pages/tabs via WebDriver
- Implements full `BrowserBackend` trait:
  - `navigate()`: Uses `driver.goto()` with timeout
  - `snapshot()`: Extracts accessibility tree via JavaScript evaluation
  - `markdown()`: Extracts page content as markdown via JS
  - `click()`: Clicks elements by ref index using JS
  - `fill()`: Fills text inputs by ref index using JS
  - `create_tab()`: Creates new browser windows/tabs
  - `close_tab()`, `list_tabs()`, `focus_tab()`: Tab management
  - `screenshot()`: Captures PNG screenshots
  - `get_cookies()`, `set_cookies()`, `clear_cookies()`: Cookie management

**Accessibility Extraction**:
- Uses JavaScript to query interactive elements (a, button, input, textarea, select, [role], etc.)
- Extracts role, name (from aria-label/placeholder/textContent), and value
- Builds A11yNode tree for snapshot responses

### Updated Modules

**`src/browser/mod.rs`**:
- Added `Firefox` variant to `BackendKind` enum
- Exported `FirefoxBbackend` and `FirefoxConfig`

**`src/config.rs`**:
- Added `FirefoxSection` for Firefox-specific configuration
- Added `to_firefox_config()` method to `AppConfig`

**`src/mcp/server.rs`**:
- Added `KovaxServer::with_firefox_full_config()` constructor
- Launches Firefox backend with full Phase 2 features (audit, rate limiting, content blocking, cookies)

**`src/main.rs`**:
- Backend selection via `KOVAX_BACKEND` environment variable:
  - `KOVAX_BACKEND=firefox`: Use real Firefox via WebDriver BiDi
  - `KOVAX_BACKEND=cdp`: Use real Chromium via CDP (default)
  - `KOVAX_BACKEND=stub`: Use in-memory stub

**`config/default.toml`**:
- Added `[backend.firefox]` section with firefox_path, headless, and proxy settings

## Architecture

```
Agent ──MCP──► KovaxServer ──► PolicyGuard ──► FirefoxBbackend
                              │                    │
                         SessionStore         geckodriver
                                              (WebDriver BiDi)
                                                   │
                                              Firefox Process
                                              (shared instance)
                                                   │
                                              Multiple Windows
                                              (per session/tab)
```

## Usage

### Environment Variable

```bash
# Use Firefox backend
KOVAX_BACKEND=firefox kovax-mcp

# Use CDP backend (default)
kovax-mcp

# Use stub backend (for testing)
KOVAX_BACKEND=stub kovax-mcp
```

### Configuration File

```toml
[backend]
kind = "firefox"

[backend.firefox]
firefox_path = "/usr/bin/firefox"  # Optional, auto-detect if empty
headless = true
proxy = "http://proxy:8080"  # Optional
```

### MCP Config (Cursor/Claude)

```json
{
  "mcpServers": {
    "kovax": {
      "command": "C:/path/to/kovax-mcp.exe",
      "env": { "KOVAX_BACKEND": "firefox" }
    }
  }
}
```

### Programmatic

```rust
use kovax_mcp::{KovaxServer, PolicyConfig, FirefoxConfig};

// With Firefox backend
let server = KovaxServer::with_firefox_full_config(
    PolicyConfig::default(),
    FirefoxConfig::default(),
    cookie_store,
    audit,
    rate_limiter,
    content_blocker,
).await?;
```

## Requirements

### Firefox Backend Requirements

1. **Firefox Installation**: Firefox must be installed on the system
   - Windows: `C:\Program Files\Mozilla Firefox\firefox.exe`
   - Linux: `/usr/bin/firefox`
   - macOS: `/Applications/Firefox.app`

2. **geckodriver**: Must be running and accessible
   - Default: `http://localhost:4444`
   - Download from: https://github.com/mozilla/geckodriver/releases
   - Run: `geckodriver --port 4444`

3. **Alternative**: Selenium Grid
   - Can connect to remote Selenium Grid instead of local geckodriver
   - Configure the WebDriver URL in the code if needed

## Technical Notes

### thirtyfour API Usage

- `WebDriver::new(url, caps)` creates a new session
- `DesiredCapabilities::firefox()` creates Firefox capabilities
- `caps.add_argument("-headless")` enables headless mode
- `caps.set_binary(path)` sets Firefox executable path
- `driver.goto(url)` navigates to URL
- `driver.execute_script(js, args)` executes JavaScript
- `driver.screenshot()` captures PNG screenshot
- `driver.cookies()` / `driver.set_cookie()` / `driver.clear_cookies()` manage cookies
- `driver.new_window(WindowType::Tab, None)` creates new tab

### Proxy Support

Firefox proxy configuration via preferences:
- HTTP proxy: `network.proxy.http`, `network.proxy.http_port`
- SOCKS5 proxy: `network.proxy.socks`, `network.proxy.socks_port`
- Proxy type: `network.proxy.type = 1` (manual)

### Limitations

- Requires geckodriver to be running separately (unlike CDP which launches Chrome directly)
- Tab management uses WebDriver window handles (less direct than CDP)
- Cookie expiry handling requires chrono conversion
- Screenshot format may differ from CDP backend

## Build Status

⚠️ **Build requires**: Visual Studio Build Tools + Windows SDK (for linking)

The implementation is complete and ready for testing on a system with:
- Rust toolchain (stable)
- Visual Studio Build Tools with C++ workload
- Windows SDK installed

## Testing

### Manual Testing

1. Install Firefox and geckodriver
2. Start geckodriver: `geckodriver --port 4444`
3. Run Kovax with Firefox backend:
   ```bash
   KOVAX_BACKEND=firefox cargo run
   ```
4. Test navigation, snapshot, click, fill operations

### Integration Testing

Create integration tests similar to CDP backend tests:
- Test navigation to various sites
- Test form filling and clicking
- Test screenshot capture
- Test cookie persistence

## Next Steps

1. **Test with real Firefox** to verify all operations work correctly
2. **Add geckodriver auto-download** (similar to thirtyfour's manager feature)
3. **Enhance error handling** for geckodriver connection failures
4. **Add support for remote Selenium Grid**
5. **Optimize tab management** to use BiDi more effectively
6. **Add Firefox-specific features** (e.g., private browsing mode)

## Files Modified

- `Cargo.toml` - Added thirtyfour dependency
- `src/browser/firefox.rs` - New Firefox backend implementation
- `src/browser/mod.rs` - Export Firefox backend, add BackendKind::Firefox
- `src/config.rs` - Add FirefoxSection and to_firefox_config()
- `src/mcp/server.rs` - Add with_firefox_full_config() constructor
- `src/main.rs` - Add Firefox backend selection
- `config/default.toml` - Add [backend.firefox] section
- `README.md` - Document Firefox backend usage
- `docs/architecture.md` - Update architecture diagram and backend table
- `CHANGELOG.md` - Document v0.5.0 changes

## Verification

```bash
# Check compilation (requires Windows SDK)
cargo check

# Run with Firefox backend
KOVAX_BACKEND=firefox cargo run

# Test with specific Firefox path
KOVAX_BACKEND=firefox KOVAX_FIREFOX_PATH=/usr/bin/firefox cargo run
```

The implementation is complete and ready for testing with a real Firefox installation and geckodriver.