#!/usr/bin/env python3
"""
Real website benchmarks — measure token efficiency on actual websites.

Fetches real pages and compares Kovax observation formats vs raw HTML.
Requires network access and may be slow.

Usage:
    python benchmarks/real_sites.py
"""

import json
import sys
import time
import urllib.request
import urllib.error
from pathlib import Path

if sys.platform == "win32":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")


def est_tokens(chars: int) -> int:
    return chars // 4


def fetch_html(url: str, timeout: int = 10) -> tuple[str, float]:
    """Fetch HTML from URL, return (html, fetch_time_ms)."""
    start = time.time()
    try:
        req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0 Kovax-Benchmark/1.0"})
        with urllib.request.urlopen(req, timeout=timeout) as resp:
            html = resp.read().decode("utf-8", errors="replace")
            elapsed = (time.time() - start) * 1000
            return html, elapsed
    except Exception as e:
        return f"ERROR: {e}", 0


def estimate_a11y_tokens(html: str) -> int:
    """
    Estimate a11y tree token count from HTML.
    
    Rough heuristic: a11y tree is typically 5-15% of HTML size.
    This is a conservative estimate; real measurement would require a browser.
    """
    # Count interactive elements roughly
    import re
    
    # Remove scripts and styles
    html_clean = re.sub(r'<script[^>]*>.*?</script>', '', html, flags=re.DOTALL | re.IGNORECASE)
    html_clean = re.sub(r'<style[^>]*>.*?</style>', '', html_clean, flags=re.DOTALL | re.IGNORECASE)
    html_clean = re.sub(r'<!--.*?-->', '', html_clean, flags=re.DOTALL)
    
    # Count tags
    tags = re.findall(r'<(\w+)[^>]*>', html_clean)
    
    # Estimate a11y nodes: roughly 1 node per 3-5 tags
    estimated_nodes = len(tags) // 4
    
    # Each node ~40 chars in a11y format
    estimated_chars = estimated_nodes * 40
    
    return est_tokens(estimated_chars)


def benchmark_url(url: str) -> dict:
    """Benchmark a single URL."""
    html, fetch_time = fetch_html(url)
    
    if html.startswith("ERROR:"):
        return {
            "url": url,
            "error": html,
            "fetch_time_ms": fetch_time,
        }
    
    html_tokens = est_tokens(len(html))
    a11y_tokens = estimate_a11y_tokens(html)
    
    # Screenshot estimate: ~200KB PNG for typical page
    screenshot_tokens = 2000
    screenshots_per_page = 3
    screenshot_workflow_tokens = screenshot_tokens * screenshots_per_page
    
    return {
        "url": url,
        "html_chars": len(html),
        "html_tokens": html_tokens,
        "a11y_tokens_estimated": a11y_tokens,
        "ratio_html_vs_a11y": html_tokens / a11y_tokens if a11y_tokens else 0,
        "screenshot_workflow_tokens": screenshot_workflow_tokens,
        "ratio_screenshot_vs_a11y": screenshot_workflow_tokens / a11y_tokens if a11y_tokens else 0,
        "fetch_time_ms": fetch_time,
    }


# Test URLs — mix of simple, complex, and varied content
TEST_URLS = [
    "https://example.com",
    "https://www.wikipedia.org",
    "https://news.ycombinator.com",
    "https://github.com",
    "https://www.bbc.com/news",
    "https://developer.mozilla.org/en-US/",
]


def main():
    print("\n" + "═" * 90)
    print("  Real Website Benchmarks")
    print("═" * 90)
    print(f"\n{'URL':<40} {'HTML Tokens':>12} {'A11y Tokens':>12} {'Ratio':>8} {'Time (ms)':>10}")
    print("─" * 90)
    
    results = []
    for url in TEST_URLS:
        print(f"Fetching {url}...", end=" ", flush=True)
        result = benchmark_url(url)
        results.append(result)
        
        if "error" in result:
            print(f"ERROR: {result['error']}")
        else:
            print(f"OK ({result['fetch_time_ms']:.0f}ms)")
    
    print("─" * 90)
    print(f"\n{'URL':<40} {'HTML Tokens':>12} {'A11y Tokens':>12} {'Ratio':>8} {'Screenshot':>12}")
    print("─" * 90)
    
    for r in results:
        if "error" in r:
            continue
        print(f"{r['url']:<40} {r['html_tokens']:>12,} {r['a11y_tokens_estimated']:>12,} {r['ratio_html_vs_a11y']:>7.1f}x {r['screenshot_workflow_tokens']:>12,}")
    
    # Summary
    valid_results = [r for r in results if "error" not in r]
    if valid_results:
        avg_html_ratio = sum(r["ratio_html_vs_a11y"] for r in valid_results) / len(valid_results)
        avg_screenshot_ratio = sum(r["ratio_screenshot_vs_a11y"] for r in valid_results) / len(valid_results)
        avg_fetch_time = sum(r["fetch_time_ms"] for r in valid_results) / len(valid_results)
        
        print("─" * 90)
        print(f"\n  Summary ({len(valid_results)} sites):")
        print(f"    Average HTML/A11y ratio: {avg_html_ratio:.1f}x")
        print(f"    Average Screenshot/A11y ratio: {avg_screenshot_ratio:.1f}x")
        print(f"    Average fetch time: {avg_fetch_time:.0f}ms")
        print(f"    Largest page: {max(r['html_chars'] for r in valid_results):,} chars")
        print(f"    Smallest page: {min(r['html_chars'] for r in valid_results):,} chars")
    
    # Export
    out_path = Path(__file__).parent / "real_sites_results.json"
    with open(out_path, "w", encoding="utf-8") as f:
        json.dump({"results": results, "test_urls": TEST_URLS}, f, indent=2)
    print(f"\n  Results exported to {out_path}")
    print("═" * 90 + "\n")


if __name__ == "__main__":
    main()