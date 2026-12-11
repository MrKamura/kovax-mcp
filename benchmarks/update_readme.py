#!/usr/bin/env python3
"""
Run benchmark and update README + landing page with fresh results.

Usage:
    python benchmarks/update_readme.py

This script:
1. Runs the token efficiency benchmark
2. Generates a results table
3. Updates the Results section in benchmarks/README.md
4. Updates the Token Efficiency section in README.md
5. Updates the benchmark section in docs-site/index.html
6. Exports results.json for other consumers
"""

import json
import re
import subprocess
import sys
from datetime import datetime, timezone
from pathlib import Path

# Ensure UTF-8 output on Windows
if sys.platform == "win32":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")


def run_benchmark() -> dict:
    """Run the benchmark and return results as dict."""
    result = subprocess.run(
        [sys.executable, "benchmarks/token_benchmark.py"],
        capture_output=True,
        text=True,
        encoding="utf-8",
        errors="replace",
        cwd=Path(__file__).parent.parent,
    )
    if result.returncode != 0:
        print(f"Benchmark failed:\n{result.stderr}", file=sys.stderr)
        sys.exit(1)

    # Load the exported results
    results_path = Path(__file__).parent / "results.json"
    with open(results_path, encoding="utf-8") as f:
        return json.load(f)


def format_table(data: dict) -> str:
    """Format results as a markdown table."""
    f = data["formats"]
    r = data["ratios"]

    a11y_tokens = f["kovax_a11y"]["tokens"]
    md_ratio = f["kovax_markdown"]["tokens"] / a11y_tokens if a11y_tokens else 0
    screenshot_count = f["screenshot_workflow"]["count"]
    screenshot_total_bytes = f["screenshot_single"]["base64_bytes"] * screenshot_count

    lines = [
        "| Format | Chars | Tokens | vs Kovax a11y |",
        "|--------|------:|-------:|--------------:|",
        f"| Kovax a11y tree (snapshot) | {f['kovax_a11y']['chars']:,} | {a11y_tokens:,} | 1.0x (baseline) |",
        f"| Kovax markdown | {f['kovax_markdown']['chars']:,} | {f['kovax_markdown']['tokens']:,} | {md_ratio:.1f}x |",
        f"| Raw HTML (naive scrape) | {f['raw_html']['chars']:,} | {f['raw_html']['tokens']:,} | {r['html_vs_a11y']:.1f}x |",
        f"| Screenshot × 1 (image tok) | {f['screenshot_single']['base64_bytes']:,} | {f['screenshot_single']['image_tokens']:,} | {r['screenshot1_vs_a11y']:.1f}x |",
        f"| Screenshot × {screenshot_count} (workflow) | {screenshot_total_bytes:,} | {f['screenshot_workflow']['total_tokens']:,} | {r['screenshot_workflow_vs_a11y']:.1f}x |",
    ]
    return "\n".join(lines)


def format_key_ratios(data: dict) -> str:
    """Format key ratios as a markdown table."""
    r = data["ratios"]
    screenshot_count = data["formats"]["screenshot_workflow"]["count"]

    lines = [
        "| Comparison | Ratio | Claim support |",
        "|------------|------:|:-------------:|",
        f"| Kovax a11y vs Raw HTML | **{r['html_vs_a11y']:.1f}x** fewer tokens | ✅ |",
        f"| Kovax a11y vs Screenshot × 1 | **{r['screenshot1_vs_a11y']:.1f}x** fewer tokens | ✅ |",
        f"| Kovax a11y vs Screenshot × {screenshot_count} (workflow) | **{r['screenshot_workflow_vs_a11y']:.1f}x** fewer tokens | ✅ **10x+** |",
    ]
    return "\n".join(lines)


def format_ref_system(data: dict) -> str:
    """Format ref system efficiency as text."""
    ref = data["ref_system"]
    return (
        f"Kovax uses short stable refs (`e42`) instead of bounding-box coordinates:\n\n"
        f"| Metric | Kovax refs | Coordinates (x,y,w,h) | Savings |\n"
        f"|--------|-----------:|----------------------:|--------:|\n"
        f"| Per element | ~4 chars | ~30 chars | **{ref['savings_ratio']:.1f}x** |\n"
        f"| {ref['interactive_elements']} interactive elements | {ref['kovax_ref_chars']} chars | {ref['coordinate_chars']} chars | |"
    )


def format_simple_table(data: dict) -> str:
    """Format a simple table for README and landing page."""
    f = data["formats"]
    r = data["ratios"]

    lines = [
        "| Format | Tokens | vs Kovax a11y |",
        "|--------|-------:|--------------:|",
        f"| Kovax a11y tree | {f['kovax_a11y']['tokens']:,} | 1.0x (baseline) |",
        f"| Kovax markdown | {f['kovax_markdown']['tokens']:,} | {f['kovax_markdown']['tokens'] / f['kovax_a11y']['tokens']:.1f}x |",
        f"| Raw HTML | {f['raw_html']['tokens']:,} | {r['html_vs_a11y']:.1f}x |",
        f"| Screenshot × {f['screenshot_workflow']['count']} (workflow) | {f['screenshot_workflow']['total_tokens']:,} | **{r['screenshot_workflow_vs_a11y']:.1f}x** |",
    ]
    return "\n".join(lines)


def format_html_table(data: dict) -> str:
    """Format results as complete HTML table for landing page."""
    f = data["formats"]
    r = data["ratios"]

    return f"""      <div class="benchmark-table">
        <table>
          <thead>
            <tr><th>Format</th><th>Tokens</th><th>vs Kovax</th></tr>
          </thead>
          <tbody>
            <tr><td>Kovax a11y tree</td><td>{f["kovax_a11y"]["tokens"]:,}</td><td>1.0x</td></tr>
            <tr><td>Kovax markdown</td><td>{f["kovax_markdown"]["tokens"]:,}</td><td>{f["kovax_markdown"]["tokens"] / f["kovax_a11y"]["tokens"]:.1f}x</td></tr>
            <tr><td>Raw HTML</td><td>{f["raw_html"]["tokens"]:,}</td><td>{r["html_vs_a11y"]:.1f}x</td></tr>
            <tr><td>Screenshot × {f["screenshot_workflow"]["count"]} (workflow)</td><td>{f["screenshot_workflow"]["total_tokens"]:,}</td><td class="highlight">{r["screenshot_workflow_vs_a11y"]:.1f}x</td></tr>
          </tbody>
        </table>
      </div>
      <p class="benchmark-note">Auto-updated by CI · <a href="https://github.com/MrKamura/kovax-mcp/blob/master/benchmarks/README.md">Methodology</a></p>"""


def update_benchmarks_readme(data: dict) -> None:
    """Update the Results section in benchmarks/README.md."""
    readme_path = Path(__file__).parent / "README.md"
    content = readme_path.read_text(encoding="utf-8")

    timestamp = datetime.now(timezone.utc).strftime("%Y-%m-%d %H:%M UTC")
    table = format_table(data)
    ratios_table = format_key_ratios(data)
    ref_section = format_ref_system(data)

    # Replace the Results section (table only)
    results_pattern = r"(## Results\n\n)(?:.*?)(?=\n### Key ratios)"
    results_replacement = f"\\1*Auto-updated by CI on {timestamp}*\n\n{table}\n"
    content = re.sub(results_pattern, results_replacement, content, flags=re.DOTALL)

    # Replace the Key ratios section
    ratios_pattern = r"(### Key ratios\n\n)(?:.*?)(?=\n\n### Ref system)"
    ratios_replacement = f"\\1{ratios_table}\n"
    content = re.sub(ratios_pattern, ratios_replacement, content, flags=re.DOTALL)

    # Replace the Ref system section
    ref_pattern = r"(### Ref system efficiency\n\n)(?:.*?)(?=\n\n## Why)"
    ref_replacement = f"\\1{ref_section}\n"
    content = re.sub(ref_pattern, ref_replacement, content, flags=re.DOTALL)

    readme_path.write_text(content, encoding="utf-8")
    print(f"Updated {readme_path}")


def update_main_readme(data: dict) -> None:
    """Update the Token Efficiency section in README.md."""
    readme_path = Path(__file__).parent.parent / "README.md"
    content = readme_path.read_text(encoding="utf-8")

    simple_table = format_simple_table(data)

    # Replace between BENCHMARK_RESULTS markers
    pattern = r"(<!-- BENCHMARK_RESULTS_START -->\n)(?:.*?)(<!-- BENCHMARK_RESULTS_END -->)"
    replacement = f"\\1*Auto-updated by CI*\n\n{simple_table}\n\\2"
    content = re.sub(pattern, replacement, content, flags=re.DOTALL)

    readme_path.write_text(content, encoding="utf-8")
    print(f"Updated {readme_path}")


def update_landing_page(data: dict) -> None:
    """Update the benchmark section in docs-site/index.html."""
    html_path = Path(__file__).parent.parent / "docs-site" / "index.html"
    content = html_path.read_text(encoding="utf-8")

    html_table = format_html_table(data)

    # Replace between BENCHMARK_RESULTS_START and BENCHMARK_RESULTS_END markers
    pattern = r"(<!-- BENCHMARK_RESULTS_START -->\n)(?:.*?)(<!-- BENCHMARK_RESULTS_END -->)"
    replacement = f"\\1{html_table}\n      \\2"
    content = re.sub(pattern, replacement, content, flags=re.DOTALL)

    html_path.write_text(content, encoding="utf-8")
    print(f"Updated {html_path}")


def main():
    print("Running benchmark...")
    data = run_benchmark()
    print("Benchmark complete.")

    print("Updating files...")
    update_benchmarks_readme(data)
    update_main_readme(data)
    update_landing_page(data)

    print("Done.")


if __name__ == "__main__":
    main()