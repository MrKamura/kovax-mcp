#!/usr/bin/env python3
"""
Master benchmark runner — executes all benchmark suites and aggregates results.

Usage:
    python benchmarks/run_all.py
"""

import json
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

if sys.platform == "win32":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")


BENCHMARKS = [
    ("token_benchmark", "Token Efficiency", "benchmarks/token_benchmark.py"),
    ("page_types", "Page Types", "benchmarks/page_types.py"),
    ("latency", "Latency", "benchmarks/latency.py"),
    ("memory", "Memory Usage", "benchmarks/memory.py"),
    ("concurrent", "Concurrent Sessions", "benchmarks/concurrent.py"),
    ("policy_overhead", "Policy Overhead", "benchmarks/policy_overhead.py"),
    ("real_sites", "Real Websites", "benchmarks/real_sites.py"),
]


def run_benchmark(name: str, display_name: str, script: str) -> dict:
    """Run a single benchmark and return its results."""
    print(f"\n{'='*90}")
    print(f"  Running: {display_name}")
    print(f"{'='*90}\n")
    
    result = subprocess.run(
        [sys.executable, script],
        capture_output=False,  # Show output
        text=True,
        encoding="utf-8",
        errors="replace",
        cwd=Path(__file__).parent.parent,
    )
    
    # Try to load results
    results_file = Path(__file__).parent / f"{name}_results.json"
    if not results_file.exists():
        # Try alternative naming
        results_file = Path(__file__).parent / f"{name}.json"
    
    data = {}
    if results_file.exists():
        with open(results_file, encoding="utf-8") as f:
            data = json.load(f)
    
    return {
        "name": name,
        "display_name": display_name,
        "success": result.returncode == 0,
        "data": data,
    }


def generate_summary(results: list[dict]) -> dict:
    """Generate aggregated summary from all benchmark results."""
    summary = {
        "timestamp": datetime.now(timezone.utc).isoformat(),
        "benchmarks_run": len(results),
        "benchmarks_passed": sum(1 for r in results if r["success"]),
        "benchmarks_failed": sum(1 for r in results if not r["success"]),
        "results": {},
    }
    
    for r in results:
        summary["results"][r["name"]] = {
            "success": r["success"],
            "display_name": r["display_name"],
        }
    
    # Extract key metrics if available
    key_metrics = {}
    
    # Token efficiency
    token_file = Path(__file__).parent / "results.json"
    if token_file.exists():
        with open(token_file, encoding="utf-8") as f:
            token_data = json.load(f)
            key_metrics["token_efficiency"] = {
                "html_vs_a11y": token_data.get("ratios", {}).get("html_vs_a11y"),
                "screenshot_vs_a11y": token_data.get("ratios", {}).get("screenshot_workflow_vs_a11y"),
            }
    
    # Memory
    memory_file = Path(__file__).parent / "memory_results.json"
    if memory_file.exists():
        with open(memory_file, encoding="utf-8") as f:
            memory_data = json.load(f)
            key_metrics["memory"] = {
                "kovax_typical_mb": memory_data.get("scenarios", {}).get("typical", {}).get("estimated_mb"),
                "playwright_mb": memory_data.get("comparisons", {}).get("playwright_chromium"),
            }
    
    # Concurrent
    concurrent_file = Path(__file__).parent / "concurrent_results.json"
    if concurrent_file.exists():
        with open(concurrent_file, encoding="utf-8") as f:
            concurrent_data = json.load(f)
            key_metrics["concurrent"] = {
                "max_sessions": concurrent_data.get("comparisons", {}).get("kovax", {}).get("max_sessions"),
                "memory_per_session_mb": concurrent_data.get("comparisons", {}).get("kovax", {}).get("memory_per_session_mb"),
            }
    
    summary["key_metrics"] = key_metrics
    
    return summary


def main():
    print("\n" + "═" * 90)
    print("  Kovax MCP — Complete Benchmark Suite")
    print("═" * 90)
    
    results = []
    for name, display_name, script in BENCHMARKS:
        result = run_benchmark(name, display_name, script)
        results.append(result)
    
    # Generate summary
    summary = generate_summary(results)
    
    # Print summary
    print("\n" + "═" * 90)
    print("  BENCHMARK SUMMARY")
    print("═" * 90)
    print(f"\n  Timestamp: {summary['timestamp']}")
    print(f"  Benchmarks run: {summary['benchmarks_run']}")
    print(f"  Passed: {summary['benchmarks_passed']}")
    print(f"  Failed: {summary['benchmarks_failed']}")
    
    print("\n## Individual Benchmarks\n")
    for r in results:
        status = "✅" if r["success"] else "❌"
        print(f"  {status} {r['display_name']}")
    
    if summary.get("key_metrics"):
        print("\n## Key Metrics\n")
        metrics = summary["key_metrics"]
        
        if "token_efficiency" in metrics:
            te = metrics["token_efficiency"]
            print(f"  Token Efficiency:")
            print(f"    HTML vs A11y: {te.get('html_vs_a11y', 'N/A')}x")
            print(f"    Screenshot vs A11y: {te.get('screenshot_vs_a11y', 'N/A')}x")
        
        if "memory" in metrics:
            mem = metrics["memory"]
            print(f"  Memory:")
            print(f"    Kovax (typical): {mem.get('kovax_typical_mb', 'N/A')} MB")
            print(f"    Playwright: {mem.get('playwright_mb', 'N/A')} MB")
        
        if "concurrent" in metrics:
            conc = metrics["concurrent"]
            print(f"  Concurrent Sessions:")
            print(f"    Max sessions: {conc.get('max_sessions', 'N/A')}")
            print(f"    Memory/session: {conc.get('memory_per_session_mb', 'N/A')} MB")
    
    # Export summary
    summary_path = Path(__file__).parent / "summary.json"
    with open(summary_path, "w", encoding="utf-8") as f:
        json.dump(summary, f, indent=2)
    
    print(f"\n  Summary exported to {summary_path}")
    print("═" * 90 + "\n")
    
    # Exit with error if any benchmark failed
    if summary["benchmarks_failed"] > 0:
        sys.exit(1)


if __name__ == "__main__":
    main()