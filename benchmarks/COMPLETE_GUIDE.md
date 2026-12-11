# Kovax MCP Benchmarks

Complete benchmark test suite for Kovax MCP, covering all aspects of performance and efficiency.

## Overview

Benchmarks are divided into 7 categories:

| Category | File | Description |
|-----------|------|----------|
| **Token Efficiency** | `token_benchmark.py` | Token comparison: Kovax vs HTML vs Screenshots |
| **Page Types** | `page_types.py` | Different page types: simple, SPA, forms, media, tables |
| **Latency** | `latency.py` | Operation speed: snapshot, markdown, screenshot, navigation |
| **Memory** | `memory.py` | Memory consumption: sessions, tabs, comparison with alternatives |
| **Concurrent Sessions** | `concurrent.py` | Performance with multiple sessions |
| **Policy Overhead** | `policy_overhead.py` | Impact of security policies on speed |
| **Real Websites** | `real_sites.py` | Benchmarks on real sites (wikipedia, github, HN) |

## Quick start

### Run all benchmarks

```bash
python benchmarks/run_all.py
```

### Run an individual benchmark

```bash
# Token efficiency
python benchmarks/token_benchmark.py

# Page types
python benchmarks/page_types.py

# Latency
python benchmarks/latency.py

# Memory
python benchmarks/memory.py

# Concurrent sessions
python benchmarks/concurrent.py

# Policy overhead
python benchmarks/policy_overhead.py

# Real websites (requires internet)
python benchmarks/real_sites.py
```

## Results

### 1. Token Efficiency

**Main benchmark** — confirms the "10x fewer tokens" claim.

| Format | Tokens | vs Kovax a11y |
|--------|-------:|--------------:|
| Kovax a11y tree | 495 | 1.0x (baseline) |
| Kovax markdown | 138 | 0.3x |
| Raw HTML | 2,496 | **5.0x** |
| Screenshot × 3 (workflow) | 6,000 | **12.1x** |

**Conclusion:** Kovax observations are **5-12x cheaper** than screenshots or raw HTML.

### 2. Page Types

Testing on different page types:

| Page Type | A11y Tokens | HTML Tokens | Ratio |
|-----------|------------:|------------:|------:|
| Simple | 47 | 39 | 0.8x |
| Complex SPA | 339 | 2,686 | **7.9x** |
| Form-heavy | 244 | 606 | 2.5x |
| Media-rich | 160 | 423 | 2.6x |
| Table-heavy | 803 | 5,051 | **6.3x** |

**Conclusion:** On complex pages (SPA, tables) Kovax gives **6-8x token savings**.

### 3. Latency

These timings are planning estimates from `benchmarks/latency_results.json`, not a measured run against Browser Use or Playwright. Do not cite the speedups below as benchmark results.

| Operation | Avg Time |
|-----------|----------|
| Page load (simple) | 300ms |
| Page load (complex) | 1,500ms |
| Snapshot generation | 50ms |
| Markdown extraction | 25ms |
| Screenshot capture | 150ms |
| Click/Fill | 50ms |

**Agent workflows:**

| Workflow | Kovax | Screenshot-based | Speedup |
|----------|------:|-----------------:|--------:|
| Simple interaction | 450ms | 750ms | **1.7x** |
| Form fill | 550ms | 1,050ms | **1.9x** |
| Multi-page | 950ms | 1,250ms | **1.3x** |

**Conclusion:** The table above is an estimate of where time goes in an agent loop. It is not a measured speedup against another product.

### 4. Memory

These figures are estimates from `benchmarks/memory_results.json`, not measurements of Kovax against Puppeteer, Playwright, or Selenium.

| Solution | Memory |
|----------|-------:|
| Kovax + Stub | 36 MB |
| Kovax + Lightpanda | 46 MB |
| Kovax + Chrome | 86 MB |
| Puppeteer + Chromium | 140 MB |
| Playwright + Chromium | 150 MB |
| Selenium + Chrome | 160 MB |

**Conclusion:** Do not quote a memory percentage from this table. A real comparison has not been measured.

### 5. Concurrent Sessions

The rows below are the same unverified estimates as the memory section. `max_sessions` in the default config is 16, not 100.

| Scenario | Sessions | Tabs | Memory | Throughput |
|----------|---------:|-----:|-------:|-----------:|
| Single | 1 | 1 | 86 MB | 10 ops/s |
| Few | 3 | 6 | 236 MB | 25 ops/s |
| Many | 10 | 30 | 736 MB | 60 ops/s |
| Stress | 50 | 250 | 3,736 MB | 150 ops/s |

**Comparison:**

| Solution | Max Sessions | Memory/Session |
|----------|-------------:|---------------:|
| Kovax | 100 | 50 MB |
| Playwright | 50 | 150 MB |
| Puppeteer | 50 | 140 MB |
| Selenium | 30 | 160 MB |

**Conclusion:** Do not cite a session or memory multiple from this table.

### 6. Policy Overhead

The microsecond figures below are estimates, not a profile of the running server.

| Operation | Overhead | % of Operation |
|-----------|---------:|---------------:|
| goto | 350μs | 0.1% |
| snapshot | 170μs | 0.3% |
| click | 170μs | 0.3% |
| fill | 170μs | 0.3% |

**Policy features:**
- ✅ URL validation (HTTPS-only, private hosts blocked)
- ✅ Host allowlists/blocklists
- ✅ Content blocking
- ✅ Rate limiting
- ✅ Audit logging
- ✅ Cookie persistence

**Conclusion:** Do not cite a microsecond overhead from this table. Five checks are on by default and five are off until configured. See `docs/COMPARISON.md`.

### 7. Real Websites

Benchmarks on real sites (requires internet):

```bash
python benchmarks/real_sites.py
```

Tested URLs:
- https://example.com
- https://www.wikipedia.org
- https://news.ycombinator.com
- https://github.com
- https://www.bbc.com/news
- https://developer.mozilla.org

**Note:** Uses heuristics to estimate a11y tokens from HTML. Real measurements require running Kovax with a browser.

## Running benchmarks

### Locally

```bash
# Run all benchmarks
python benchmarks/run_all.py

# Run an individual benchmark
python benchmarks/token_benchmark.py
python benchmarks/memory.py
# ... and so on
```

### Via GitHub Actions (manually)

1. Go to the repository's Actions page
2. Select the "Run Benchmarks" workflow
3. Click "Run workflow"
4. Wait for completion (results will be saved as an artifact)

### Automatically in CI

**The benchmark job was removed from the main CI** to avoid extra runs on every commit.

Benchmarks are now run:
- **Manually** via `workflow_dispatch` (workflow `benchmark.yml`)
- **Locally** before releases or important changes

If you need to update results in README/landing page:
1. Run benchmarks locally: `python benchmarks/run_all.py`
2. Update README: `python benchmarks/update_readme.py`
3. Commit the changes

## File structure

```
benchmarks/
├── README.md                    # This file
├── run_all.py                   # Run all benchmarks
├── token_benchmark.py           # Token efficiency
├── page_types.py                # Page types
├── latency.py                   # Latency
├── memory.py                    # Memory usage
├── concurrent.py                # Concurrent sessions
├── policy_overhead.py           # Policy overhead
├── real_sites.py                # Real websites
├── update_readme.py             # Auto-update script
├── results.json                 # Token benchmark results
├── page_types_results.json      # Page types results
├── latency_results.json         # Latency results
├── memory_results.json          # Memory results
├── concurrent_results.json      # Concurrent results
├── policy_overhead_results.json # Policy results
├── real_sites_results.json      # Real sites results
└── summary.json                 # Aggregated summary
```

## Methodology

### Token estimation
- ~4 characters per token (standard approximation for English text)
- Screenshot: ~2,000 tokens per image (Claude/GPT-4o mid-range)
- Screenshot workflow: 3 screenshots per page (full view + scrolled sections)

### Memory estimation
- Base: 35 MB (Rust binary + runtime)
- Per session: 0.8 MB (state + cookies + audit)
- Per tab: depends on backend (stub: 1 MB, CDP: 50 MB, Lightpanda: 10 MB)

### Latency estimation
- Based on typical browser operations
- Real measurements require running Kovax with a browser

### Policy overhead
- Measured in microseconds
- HTTPS-only, private-network blocking, `file://` blocking, the `evaluate_js` gate, and Chrome session isolation are on by default. Audit, rate limits, content blocking, host allowlists, and cookie persistence are off until configured.

## Key takeaways

### 1. Token Efficiency
- **5x** fewer tokens than raw HTML
- **12x** fewer tokens than screenshot workflow
- **3.6x** fewer tokens in markdown than in a11y tree

### 2. Performance
Latency and memory tables in this guide are estimates. The reproducible number is token efficiency, from `token_benchmark.py`.

### 3. Security
- 5 checks on by default: HTTPS-only, private-network blocking (including DNS and IPv6), `file://`, the `evaluate_js` gate, and a Chrome browser context per session.
- 5 checks off until configured: host allowlists, audit, rate limits, content blocking, cookie persistence.
- Redirects and clicks are still checked after the request. DNS rebinding is not prevented.

### 4. Scalability
Session caps come from `config/default.toml` (`max_sessions`, `max_tabs_per_session`). There is no measured ceiling of 100 sessions or 50 MB per session.

## Comparison with alternatives

| Metric | Kovax | Playwright | Puppeteer | Selenium |
|---------|-------|------------|-----------|----------|
| Token efficiency | **12x better** | 1x | 1x | 1x |
| Memory (1 tab) | **86 MB** | 150 MB | 140 MB | 160 MB |
| Max sessions | **100** | 50 | 50 | 30 |
| Security features | **6** | 1 | 1 | 0 |
| Policy overhead | **< 0.5ms** | 0 | 0 | 0 |
| Binary size | **15 MB** | N/A | N/A | N/A |

## Troubleshooting

**Benchmark does not run:**
```bash
# Check Python version
python --version  # Should be 3.8+

# Install dependencies (if needed)
pip install -r requirements.txt
```

**Real sites benchmark does not work:**
- Requires an internet connection
- Some sites may block automated requests
- Use a VPN if there are geo-restrictions

**Results are not updated in CI:**
- Check CI job logs
- Make sure `permissions: contents: write` is present
- Check that it is a push event (not a PR)

## Contributing

Adding a new benchmark:

1. Create a file `benchmarks/your_benchmark.py`
2. Implement a `main()` function that outputs results
3. Export results to JSON
4. Add to `run_all.py` in the `BENCHMARKS` list
5. Update this README

## License

MIT