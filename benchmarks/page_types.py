#!/usr/bin/env python3
"""
Page type benchmarks — different page structures and complexities.

Tests token efficiency across:
- Simple page (minimal content)
- Complex SPA (heavy JavaScript, dynamic content)
- Form-heavy page (many input fields)
- Media-rich page (images, videos)
- Table-heavy page (data tables)
"""

import json
import sys
from dataclasses import dataclass, field
from pathlib import Path

if sys.platform == "win32":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")


def est_tokens(chars: int) -> int:
    return chars // 4


@dataclass
class A11yNode:
    ref_id: str
    role: str
    name: str
    value: str | None = None
    children: list["A11yNode"] = field(default_factory=list)


def format_a11y_tree(node: A11yNode, depth: int = 0) -> str:
    indent = "  " * depth
    line = f'{indent}- {node.role} "{node.name}" [ref={node.ref_id}]'
    if node.value is not None:
        line += f' value="{node.value}"'
    out = line
    for child in node.children:
        out += "\n" + format_a11y_tree(child, depth + 1)
    return out


def simple_page_tree() -> A11yNode:
    """Minimal page: just a heading and a paragraph."""
    return A11yNode(
        ref_id="root",
        role="RootWebArea",
        name="Simple Page",
        children=[
            A11yNode("e1", "heading", "Hello World"),
            A11yNode("e2", "paragraph", "This is a simple page with minimal content."),
        ],
    )


def simple_page_html() -> str:
    return """<!DOCTYPE html>
<html>
<head><title>Simple Page</title></head>
<body>
<h1>Hello World</h1>
<p>This is a simple page with minimal content.</p>
</body>
</html>"""


def complex_spa_tree() -> A11yNode:
    """Complex SPA: navigation, sidebar, main content, footer, modals."""
    nav_items = [A11yNode(f"nav{i}", "link", f"Nav Item {i}") for i in range(1, 11)]
    sidebar_items = [A11yNode(f"side{i}", "link", f"Sidebar {i}") for i in range(1, 6)]
    
    return A11yNode(
        ref_id="root",
        role="RootWebArea",
        name="Complex SPA Dashboard",
        children=[
            A11yNode("header", "banner", "Header", children=[
                A11yNode("logo", "link", "Logo"),
                A11yNode("search", "searchbox", "Search", value=""),
                A11yNode("user_menu", "button", "User Menu"),
            ]),
            A11yNode("nav", "navigation", "Main Navigation", children=nav_items),
            A11yNode("sidebar", "complementary", "Sidebar", children=sidebar_items),
            A11yNode("main", "main", "Main Content", children=[
                A11yNode("h1", "heading", "Dashboard"),
                A11yNode("stats", "region", "Statistics", children=[
                    A11yNode("stat1", "text", "Users: 1,234"),
                    A11yNode("stat2", "text", "Revenue: $56,789"),
                    A11yNode("stat3", "text", "Orders: 456"),
                ]),
                A11yNode("chart", "img", "Revenue Chart"),
                A11yNode("table", "table", "Recent Orders"),
            ]),
            A11yNode("footer", "contentinfo", "Footer", children=[
                A11yNode("copyright", "text", "© 2025 Company"),
                A11yNode("links", "navigation", "Footer Links"),
            ]),
            A11yNode("modal", "dialog", "Settings Modal", value="hidden"),
        ],
    )


def complex_spa_html() -> str:
    # Simulate a heavy SPA with lots of markup
    html = ['<!DOCTYPE html><html><head><title>Complex SPA Dashboard</title>']
    html.append('<script src="bundle.js"></script><script src="vendor.js"></script>')
    html.append('</head><body><div id="root">')
    html.append('<header class="site-header"><nav class="main-nav">')
    for i in range(10):
        html.append(f'<a href="/page{i}" class="nav-link">Nav Item {i}</a>')
    html.append('</nav></header>')
    html.append('<aside class="sidebar">')
    for i in range(5):
        html.append(f'<a href="/side{i}">Sidebar {i}</a>')
    html.append('</aside>')
    html.append('<main class="dashboard">')
    html.append('<h1>Dashboard</h1>')
    html.append('<div class="stats-grid">')
    for i in range(20):
        html.append(f'<div class="stat-card"><span class="label">Metric {i}</span><span class="value">{i * 100}</span></div>')
    html.append('</div>')
    html.append('<canvas id="chart"></canvas>')
    html.append('<table class="data-table"><thead><tr>')
    for col in range(8):
        html.append(f'<th>Column {col}</th>')
    html.append('</tr></thead><tbody>')
    for row in range(50):
        html.append('<tr>')
        for col in range(8):
            html.append(f'<td>Data {row}-{col}</td>')
        html.append('</tr>')
    html.append('</tbody></table>')
    html.append('</main>')
    html.append('<footer class="site-footer"><p>© 2025 Company</p></footer>')
    html.append('</div></body></html>')
    return "".join(html)


def form_heavy_tree() -> A11yNode:
    """Page with many form fields."""
    fields = []
    for i in range(1, 21):
        if i % 4 == 0:
            fields.append(A11yNode(f"f{i}", "textbox", f"Text Field {i}", value=""))
        elif i % 4 == 1:
            fields.append(A11yNode(f"f{i}", "checkbox", f"Checkbox {i}"))
        elif i % 4 == 2:
            fields.append(A11yNode(f"f{i}", "combobox", f"Select {i}"))
        else:
            fields.append(A11yNode(f"f{i}", "radio", f"Radio {i}"))
    
    return A11yNode(
        ref_id="root",
        role="RootWebArea",
        name="Registration Form",
        children=[
            A11yNode("form", "form", "Registration Form", children=fields + [
                A11yNode("submit", "button", "Submit"),
                A11yNode("reset", "button", "Reset"),
            ]),
        ],
    )


def form_heavy_html() -> str:
    html = ['<!DOCTYPE html><html><head><title>Registration Form</title></head><body>']
    html.append('<form class="registration">')
    for i in range(1, 21):
        if i % 4 == 0:
            html.append(f'<div class="field"><label for="f{i}">Text Field {i}</label><input type="text" id="f{i}" name="f{i}"></div>')
        elif i % 4 == 1:
            html.append(f'<div class="field"><input type="checkbox" id="f{i}" name="f{i}"><label for="f{i}">Checkbox {i}</label></div>')
        elif i % 4 == 2:
            html.append(f'<div class="field"><label for="f{i}">Select {i}</label><select id="f{i}" name="f{i}"><option>Option 1</option><option>Option 2</option></select></div>')
        else:
            html.append(f'<div class="field"><input type="radio" id="f{i}" name="group{i}"><label for="f{i}">Radio {i}</label></div>')
    html.append('<button type="submit">Submit</button>')
    html.append('<button type="reset">Reset</button>')
    html.append('</form></body></html>')
    return "".join(html)


def media_rich_tree() -> A11yNode:
    """Page with lots of images and videos."""
    media = []
    for i in range(1, 16):
        if i % 3 == 0:
            media.append(A11yNode(f"img{i}", "img", f"Image {i}"))
        elif i % 3 == 1:
            media.append(A11yNode(f"vid{i}", "video", f"Video {i}"))
        else:
            media.append(A11yNode(f"audio{i}", "audio", f"Audio {i}"))
    
    return A11yNode(
        ref_id="root",
        role="RootWebArea",
        name="Media Gallery",
        children=[
            A11yNode("gallery", "main", "Media Gallery", children=media),
        ],
    )


def media_rich_html() -> str:
    html = ['<!DOCTYPE html><html><head><title>Media Gallery</title></head><body>']
    html.append('<div class="gallery">')
    for i in range(1, 16):
        if i % 3 == 0:
            html.append(f'<figure><img src="/img{i}.jpg" alt="Image {i}" width="800" height="600"><figcaption>Image {i}</figcaption></figure>')
        elif i % 3 == 1:
            html.append(f'<figure><video controls src="/vid{i}.mp4" width="800" height="600"></video><figcaption>Video {i}</figcaption></figure>')
        else:
            html.append(f'<figure><audio controls src="/audio{i}.mp3"></audio><figcaption>Audio {i}</figcaption></figure>')
    html.append('</div></body></html>')
    return "".join(html)


def table_heavy_tree() -> A11yNode:
    """Page dominated by large data tables."""
    rows = [A11yNode(f"row{i}", "row", f"Row {i}") for i in range(1, 101)]
    
    return A11yNode(
        ref_id="root",
        role="RootWebArea",
        name="Data Table",
        children=[
            A11yNode("table", "table", "Sales Data", children=rows),
        ],
    )


def table_heavy_html() -> str:
    html = ['<!DOCTYPE html><html><head><title>Data Table</title></head><body>']
    html.append('<table class="data"><thead><tr>')
    for col in range(10):
        html.append(f'<th>Column {col}</th>')
    html.append('</tr></thead><tbody>')
    for row in range(100):
        html.append(f'<tr id="row{row}">')
        for col in range(10):
            html.append(f'<td>Data {row}-{col}</td>')
        html.append('</tr>')
    html.append('</tbody></table></body></html>')
    return "".join(html)


def count_interactive(node: A11yNode) -> int:
    interactive_roles = {"link", "button", "textbox", "searchbox", "checkbox", "radio", "combobox", "menuitem", "tab"}
    count = 1 if node.role in interactive_roles else 0
    for child in node.children:
        count += count_interactive(child)
    return count


def benchmark_page_type(name: str, tree_func, html_func) -> dict:
    """Benchmark a single page type."""
    tree = tree_func()
    html = html_func()
    
    a11y_text = format_a11y_tree(tree)
    a11y_with_header = f"URL: https://example.com/{name}\nTitle: {name}\n\n{a11y_text}"
    
    a11y_tokens = est_tokens(len(a11y_with_header))
    html_tokens = est_tokens(len(html))
    
    interactive = count_interactive(tree)
    
    return {
        "name": name,
        "a11y_chars": len(a11y_with_header),
        "a11y_tokens": a11y_tokens,
        "html_chars": len(html),
        "html_tokens": html_tokens,
        "ratio": html_tokens / a11y_tokens if a11y_tokens else 0,
        "interactive_elements": interactive,
    }


def main():
    page_types = [
        ("simple", simple_page_tree, simple_page_html),
        ("complex_spa", complex_spa_tree, complex_spa_html),
        ("form_heavy", form_heavy_tree, form_heavy_html),
        ("media_rich", media_rich_tree, media_rich_html),
        ("table_heavy", table_heavy_tree, table_heavy_html),
    ]
    
    results = []
    print("\n" + "═" * 80)
    print("  Page Type Benchmarks")
    print("═" * 80)
    print(f"\n{'Page Type':<20} {'A11y Tokens':>12} {'HTML Tokens':>12} {'Ratio':>8} {'Interactive':>12}")
    print("─" * 80)
    
    for name, tree_func, html_func in page_types:
        result = benchmark_page_type(name, tree_func, html_func)
        results.append(result)
        print(f"{name:<20} {result['a11y_tokens']:>12,} {result['html_tokens']:>12,} {result['ratio']:>7.1f}x {result['interactive_elements']:>12}")
    
    print("─" * 80)
    
    # Summary
    avg_ratio = sum(r["ratio"] for r in results) / len(results)
    print(f"\n  Average HTML/A11y ratio: {avg_ratio:.1f}x")
    print(f"  Best case: {min(r['ratio'] for r in results):.1f}x")
    print(f"  Worst case: {max(r['ratio'] for r in results):.1f}x")
    
    # Export
    out_path = Path(__file__).parent / "page_types_results.json"
    with open(out_path, "w", encoding="utf-8") as f:
        json.dump({"page_types": results, "average_ratio": avg_ratio}, f, indent=2)
    print(f"\n  Results exported to {out_path}")
    print("═" * 80 + "\n")


if __name__ == "__main__":
    main()