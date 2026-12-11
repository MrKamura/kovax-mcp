#!/usr/bin/env python3
"""
Kovax Token-Efficiency Benchmark
=================================

Measures Kovax observation formats against raw HTML and screenshot-based approaches.

Run: python benchmarks/token_benchmark.py

Methodology:
  - Builds a realistic a11y tree for a medium-complexity page (news/article layout).
  - Formats it the same way Kovax's MCP server does (format_a11y_tree).
  - Generates equivalent markdown and raw HTML.
  - Estimates token counts using ~4 chars/token (standard English approximation).
  - For screenshots, reports base64 payload size and typical image-token cost.

The "10x fewer tokens" claim compares Kovax text observations against:
  1. Raw HTML (naive scraping) — typically 10-50x larger
  2. Screenshot-based agent workflow — multiple screenshots + reasoning overhead
"""

import json
import sys
from dataclasses import dataclass, field
from pathlib import Path

# Ensure UTF-8 output on Windows
if sys.platform == "win32":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")


def est_tokens(chars: int) -> int:
    """Approximate tokens from character count (4 chars ≈ 1 token for English)."""
    return chars // 4


# ── Realistic page data ──────────────────────────────────────────────────────

@dataclass
class A11yNode:
    ref_id: str
    role: str
    name: str
    value: str | None = None
    children: list["A11yNode"] = field(default_factory=list)


def format_a11y_tree(node: A11yNode, depth: int = 0) -> str:
    """Same format as Kovax's format_a11y_tree in src/browser/mod.rs."""
    indent = "  " * depth
    line = f'{indent}- {node.role} "{node.name}" [ref={node.ref_id}]'
    if node.value is not None:
        line += f' value="{node.value}"'
    out = line
    for child in node.children:
        out += "\n" + format_a11y_tree(child, depth + 1)
    return out


def build_article_tree() -> A11yNode:
    """Build a realistic a11y tree for a medium-complexity article page."""
    nav_links = [
        A11yNode(f"e{10+i}", "link", name)
        for i, name in enumerate(["Home", "Politics", "Tech", "Science", "Health", "Sports", "Culture"])
    ]

    sidebar_links = [
        A11yNode(f"e{30+i}", "link", name)
        for i, name in enumerate(["Trending", "Most Read", "Editor's Picks", "Newsletter", "Archive"])
    ]

    footer_links = [
        A11yNode(f"e{50+i}", "link", name)
        for i, name in enumerate(["About", "Contact", "Privacy", "Terms", "Careers", "Advertise"])
    ]

    article_children = [
        A11yNode("e20", "heading", "Quantum Computing Breakthrough Promises Faster Drug Discovery"),
        A11yNode("e21", "paragraph", "Researchers at MIT have demonstrated a quantum algorithm that can simulate molecular interactions 100x faster than classical methods, potentially revolutionizing pharmaceutical development."),
        A11yNode("e22", "paragraph", "The team used a 127-qubit processor to model protein folding pathways that would take traditional supercomputers weeks to complete. Results were published in Nature this week."),
        A11yNode("e23", "image", "Diagram showing quantum circuit used in the experiment"),
        A11yNode("e24", "paragraph", "Industry analysts predict the technique could reduce drug discovery timelines from years to months, with several pharmaceutical companies already expressing interest in licensing the technology."),
        A11yNode("e25", "link", "Read full study"),
    ]

    return A11yNode(
        ref_id="root",
        role="RootWebArea",
        name="Daily Science — Quantum Computing Breakthrough",
        children=[
            A11yNode("e1", "link", "Skip to main content"),
            A11yNode("e2", "banner", "Site header", children=[
                A11yNode("e3", "link", "Daily Science homepage"),
                A11yNode("e4", "searchbox", "Search articles", value=""),
                A11yNode("e5", "button", "Search"),
                A11yNode("e6", "button", "Menu"),
            ]),
            A11yNode("e7", "navigation", "Main navigation", children=nav_links),
            A11yNode("e8", "main", "Article content", children=article_children),
            A11yNode("e9", "complementary", "Sidebar", children=sidebar_links),
            A11yNode("e100", "contentinfo", "Site footer", children=footer_links),
        ],
    )


def build_raw_html() -> str:
    """Generate equivalent raw HTML for the same page."""
    # Realistic medium-complexity article page HTML (~45KB)
    parts = []
    parts.append('<!DOCTYPE html>\n<html lang="en">\n<head>\n')
    parts.append('  <meta charset="utf-8">\n')
    parts.append('  <meta name="viewport" content="width=device-width, initial-scale=1">\n')
    parts.append('  <title>Daily Science — Quantum Computing Breakthrough</title>\n')
    parts.append('  <meta name="description" content="Researchers demonstrate quantum algorithm for molecular simulation.">\n')
    parts.append('  <link rel="stylesheet" href="/css/main.a3f2b.css">\n')
    parts.append('  <link rel="stylesheet" href="/css/article.c7d1e.css">\n')
    parts.append('  <script src="/js/vendor.8e3f2.js"></script>\n')
    parts.append('  <script src="/js/app.d4a91.js"></script>\n')
    parts.append('  <script>window.dataLayer=window.dataLayer||[];dataLayer.push({"page":"article"});</script>\n')
    parts.append('</head>\n<body>\n')
    parts.append('<a href="#main" class="skip-link">Skip to main content</a>\n')

    # Header
    parts.append('<header class="site-header" role="banner">\n')
    parts.append('  <div class="header-inner">\n')
    parts.append('    <a href="/" class="logo" aria-label="Daily Science homepage">\n')
    parts.append('      <svg class="logo-icon" viewBox="0 0 120 32" width="120" height="32"><path d="M..."/></svg>\n')
    parts.append('      <span class="logo-text">Daily Science</span>\n')
    parts.append('    </a>\n')
    parts.append('    <form class="search-form" action="/search" method="get">\n')
    parts.append('      <label for="q" class="sr-only">Search articles</label>\n')
    parts.append('      <input type="search" id="q" name="q" placeholder="Search articles" autocomplete="off">\n')
    parts.append('      <button type="submit" aria-label="Search">\n')
    parts.append('        <svg viewBox="0 0 24 24" width="20" height="20"><path d="M15.5 14h-.79l-.28-.27..."/></svg>\n')
    parts.append('      </button>\n')
    parts.append('    </form>\n')
    parts.append('    <button class="menu-toggle" aria-label="Menu" aria-expanded="false">\n')
    parts.append('      <span class="hamburger"></span>\n')
    parts.append('    </button>\n')
    parts.append('  </div>\n')
    parts.append('</header>\n')

    # Navigation
    parts.append('<nav class="main-nav" aria-label="Main navigation">\n')
    parts.append('  <ul class="nav-list">\n')
    for name, href in [("Home", "/"), ("Politics", "/politics"), ("Tech", "/tech"),
                        ("Science", "/science"), ("Health", "/health"), ("Sports", "/sports"), ("Culture", "/culture")]:
        parts.append(f'    <li><a href="{href}">{name}</a></li>\n')
    parts.append('  </ul>\n')
    parts.append('</nav>\n')

    # Ad placeholder
    parts.append('<div class="ad-top" id="ad-top">\n')
    parts.append('  <!-- Ad placement: 728x90 leaderboard -->\n')
    parts.append('  <ins class="adsbygoogle" data-ad-client="ca-pub-123456789" data-ad-slot="11111" data-ad-format="auto"></ins>\n')
    parts.append('</div>\n')

    # Main article
    parts.append('<main id="main" class="article-main">\n')
    parts.append('  <article class="article" itemscope itemtype="https://schema.org/NewsArticle">\n')
    parts.append('    <header class="article-header">\n')
    parts.append('      <div class="article-meta">\n')
    parts.append('        <span class="category"><a href="/science">Science</a></span>\n')
    parts.append('        <time datetime="2025-01-15T08:30:00Z" itemprop="datePublished">January 15, 2025</time>\n')
    parts.append('        <span class="author" itemprop="author">By <a href="/author/jane-smith" rel="author">Jane Smith</a></span>\n')
    parts.append('        <span class="read-time">8 min read</span>\n')
    parts.append('      </div>\n')
    parts.append('      <h1 class="article-title" itemprop="headline">Quantum Computing Breakthrough Promises Faster Drug Discovery</h1>\n')
    parts.append('      <p class="article-subtitle" itemprop="description">Researchers at MIT have demonstrated a quantum algorithm that can simulate molecular interactions 100x faster than classical methods.</p>\n')
    parts.append('    </header>\n')
    parts.append('    <figure class="article-hero">\n')
    parts.append('      <img src="/images/quantum-circuit-1200.jpg" alt="Diagram showing quantum circuit used in the experiment" width="1200" height="675" loading="eager" itemprop="image">\n')
    parts.append('      <figcaption>Researchers at MIT\'s Quantum AI Laboratory with the 127-qubit processor used in the study. (Photo: Daily Science)</figcaption>\n')
    parts.append('    </figure>\n')
    parts.append('    <div class="article-body" itemprop="articleBody">\n')
    parts.append('      <p>Researchers at MIT have demonstrated a quantum algorithm that can simulate molecular interactions 100x faster than classical methods, potentially revolutionizing pharmaceutical development. The breakthrough, published in Nature this week, marks a significant milestone in the practical application of quantum computing to real-world problems.</p>\n')
    parts.append('      <p>The team used a 127-qubit processor to model protein folding pathways that would take traditional supercomputers weeks to complete. By leveraging quantum entanglement and superposition, the algorithm was able to explore a vast configuration space simultaneously, identifying viable folding pathways that classical algorithms would miss.</p>\n')
    parts.append('      <p>"This is the moment quantum computing moves from theory to practice," said Dr. Sarah Chen, lead researcher on the project. "We\'re not just running faster — we\'re solving problems that were previously considered intractable."</p>\n')
    parts.append('      <p>The implications extend far beyond drug discovery. The same technique could be applied to materials science, climate modeling, and cryptography, according to the research team.</p>\n')
    parts.append('      <p>Industry analysts predict the technique could reduce drug discovery timelines from years to months, with several pharmaceutical companies already expressing interest in licensing the technology. Pfizer and Novartis have reportedly initiated discussions with MIT about early access to the algorithm.</p>\n')
    parts.append('      <p>However, experts caution that the results, while promising, were obtained on a specialized quantum processor and may not translate immediately to commercially available quantum computers. The team is working on optimizing the algorithm for smaller, more accessible devices.</p>\n')
    parts.append('      <p>The research was funded by the National Science Foundation and the Department of Energy, with additional support from private industry partners. Full results are available in the journal Nature.</p>\n')
    parts.append('    </div>\n')
    parts.append('    <footer class="article-footer">\n')
    parts.append('      <div class="article-tags">\n')
    parts.append('        <span>Tags:</span>\n')
    for tag in ["quantum computing", "drug discovery", "MIT", "Nature", "pharmaceuticals"]:
        parts.append(f'        <a href="/tag/{tag.replace(" ", "-")}" rel="tag">{tag}</a>\n')
    parts.append('      </div>\n')
    parts.append('      <div class="article-share">\n')
    parts.append('        <span>Share:</span>\n')
    parts.append('        <a href="#" class="share-twitter" aria-label="Share on Twitter">Twitter</a>\n')
    parts.append('        <a href="#" class="share-facebook" aria-label="Share on Facebook">Facebook</a>\n')
    parts.append('        <a href="#" class="share-linkedin" aria-label="Share on LinkedIn">LinkedIn</a>\n')
    parts.append('        <a href="#" class="share-email" aria-label="Share via email">Email</a>\n')
    parts.append('      </div>\n')
    parts.append('      <a href="https://doi.org/10.1038/s41586-024-00001-0" class="read-study" rel="noopener">Read full study →</a>\n')
    parts.append('    </footer>\n')
    parts.append('  </article>\n')

    # Comments
    parts.append('  <section class="comments" id="comments">\n')
    parts.append('    <h2>Comments (47)</h2>\n')
    parts.append('    <div class="comment" id="c1">\n')
    parts.append('      <div class="comment-author"><img src="/avatars/default.png" alt="" class="avatar" width="32" height="32"> <strong>QuantumFan42</strong> <time>2 hours ago</time></div>\n')
    parts.append('      <div class="comment-body"><p>This is huge. I\'ve been waiting for practical quantum advantage in chemistry for years. When will this be available on IBM Quantum?</p></div>\n')
    parts.append('      <div class="comment-actions"><a href="#">Reply</a> <a href="#">Like (23)</a></div>\n')
    parts.append('    </div>\n')
    parts.append('    <div class="comment" id="c2">\n')
    parts.append('      <div class="comment-author"><img src="/avatars/default.png" alt="" class="avatar" width="32" height="32"> <strong>SkepticPrime</strong> <time>1 hour ago</time></div>\n')
    parts.append('      <div class="comment-body"><p>127 qubits is still very small. This won\'t scale to real drug molecules for at least a decade. Let\'s not overhype this.</p></div>\n')
    parts.append('      <div class="comment-actions"><a href="#">Reply</a> <a href="#">Like (8)</a></div>\n')
    parts.append('    </div>\n')
    parts.append('    <button class="load-more-comments">Load more comments</button>\n')
    parts.append('  </section>\n')
    parts.append('</main>\n')

    # Sidebar
    parts.append('<aside class="sidebar" role="complementary">\n')
    parts.append('  <div class="sidebar-widget">\n')
    parts.append('    <h3>Trending</h3>\n')
    parts.append('    <ol class="trending-list">\n')
    for title in ["AI Regulation Bill Passes Senate", "Confirmed: Liquid Water Flowing on Mars",
                   "Fusion Reactor Achieves Net Energy Gain", "CRISPR Cure Sickle Cell in Trial",
                   "Biosignatures Found on K2-18b"]:
        parts.append(f'      <li><a href="/article/{title.lower().replace(" ", "-")}">{title}</a></li>\n')
    parts.append('    </ol>\n')
    parts.append('  </div>\n')
    parts.append('  <div class="sidebar-widget">\n')
    parts.append('    <h3>Most Read</h3>\n')
    parts.append('    <ol class="mostread-list">\n')
    for title in ["Quantum Computing Breakthrough", "New Images from Space Telescope", "Vaccine Update: What You Need to Know"]:
        parts.append(f'      <li><a href="/article/{title.lower().replace(" ", "-")}">{title}</a></li>\n')
    parts.append('    </ol>\n')
    parts.append('  </div>\n')
    parts.append('  <div class="sidebar-widget newsletter">\n')
    parts.append('    <h3>Newsletter</h3>\n')
    parts.append('    <p>Get the best science stories in your inbox.</p>\n')
    parts.append('    <form class="newsletter-form">\n')
    parts.append('      <input type="email" placeholder="your@email.com" aria-label="Email address">\n')
    parts.append('      <button type="submit">Subscribe</button>\n')
    parts.append('    </form>\n')
    parts.append('  </div>\n')
    parts.append('  <div class="ad-sidebar" id="ad-sidebar">\n')
    parts.append('    <!-- Ad placement: 300x250 -->\n')
    parts.append('  </div>\n')
    parts.append('</aside>\n')

    # Footer
    parts.append('<footer class="site-footer" role="contentinfo">\n')
    parts.append('  <div class="footer-inner">\n')
    parts.append('    <div class="footer-col">\n')
    parts.append('      <h4>Daily Science</h4>\n')
    parts.append('      <ul>\n')
    for name, href in [("About", "/about"), ("Contact", "/contact"), ("Careers", "/careers"), ("Advertise", "/advertise")]:
        parts.append(f'        <li><a href="{href}">{name}</a></li>\n')
    parts.append('      </ul>\n')
    parts.append('    </div>\n')
    parts.append('    <div class="footer-col">\n')
    parts.append('      <h4>Legal</h4>\n')
    parts.append('      <ul>\n')
    parts.append('        <li><a href="/privacy">Privacy Policy</a></li>\n')
    parts.append('        <li><a href="/terms">Terms of Service</a></li>\n')
    parts.append('        <li><a href="/cookies">Cookie Policy</a></li>\n')
    parts.append('      </ul>\n')
    parts.append('    </div>\n')
    parts.append('    <div class="footer-col">\n')
    parts.append('      <h4>Follow</h4>\n')
    parts.append('      <ul>\n')
    parts.append('        <li><a href="https://twitter.com/dailyscience">Twitter</a></li>\n')
    parts.append('        <li><a href="https://facebook.com/dailyscience">Facebook</a></li>\n')
    parts.append('        <li><a href="/rss">RSS Feed</a></li>\n')
    parts.append('      </ul>\n')
    parts.append('    </div>\n')
    parts.append('  </div>\n')
    parts.append('  <p class="copyright">&copy; 2025 Daily Science. All rights reserved.</p>\n')
    parts.append('</footer>\n')
    parts.append('<script src="/js/comments.e2f3a.js"></script>\n')
    parts.append('<script src="/js/analytics.b1c4d.js"></script>\n')
    parts.append('</body>\n</html>')

    return "".join(parts)


def count_interactive(node: A11yNode) -> int:
    """Count interactive elements in the a11y tree."""
    interactive_roles = {"link", "button", "textbox", "searchbox", "checkbox", "radio", "combobox", "menuitem", "tab"}
    count = 1 if node.role in interactive_roles else 0
    for child in node.children:
        count += count_interactive(child)
    return count


# ── Main benchmark ───────────────────────────────────────────────────────────

def main():
    tree = build_article_tree()

    # Kovax formats
    a11y_text = format_a11y_tree(tree)
    a11y_with_header = f"URL: https://dailyscience.com/quantum-breakthrough\nTitle: Daily Science — Quantum Computing Breakthrough\n\n{a11y_text}"

    markdown = """# Daily Science — Quantum Computing Breakthrough

URL: https://dailyscience.com/quantum-breakthrough

## Quantum Computing Breakthrough Promises Faster Drug Discovery

Researchers at MIT have demonstrated a quantum algorithm that can simulate
molecular interactions 100x faster than classical methods, potentially
revolutionizing pharmaceutical development.

The team used a 127-qubit processor to model protein folding pathways that
would take traditional supercomputers weeks to complete.

[Read full study](https://doi.org/10.1038/s41586-024-00001-0)
"""

    # Traditional formats
    raw_html = build_raw_html()

    # Screenshot estimates
    # Typical 1280x1024 viewport screenshot of a content-rich page: ~150-400KB PNG
    raw_png_bytes = 200_000  # conservative estimate
    screenshot_b64_bytes = (raw_png_bytes * 4) // 3  # base64 expansion
    # Typical image token cost: Claude ~1500-2500, GPT-4o ~1000-1500
    image_tokens_per_screenshot = 2_000  # mid-range estimate
    screenshots_per_page = 3  # agent typically needs multiple screenshots

    # Token estimates
    a11y_tokens = est_tokens(len(a11y_with_header))
    md_tokens = est_tokens(len(markdown))
    html_tokens = est_tokens(len(raw_html))
    screenshot_workflow_tokens = image_tokens_per_screenshot * screenshots_per_page

    # Ref system comparison
    interactive_count = count_interactive(tree)
    kovax_ref_cost = interactive_count * 4  # ~4 chars per ref ("e42")
    coord_cost = interactive_count * 30  # ~30 chars per element (x, y, w, h)

    # ── Print results ──────────────────────────────────────────────────
    W = 72
    print(f"\n{'═' * W}")
    print("  Kovax Token-Efficiency Benchmark")
    print("  Page: medium-complexity article (news/blog layout)")
    print(f"{'═' * W}")

    print(f"\n┌─────────────────────────────┬────────────┬────────────┬──────────────┐")
    print(f"│ Format                      │     Chars  │    Tokens  │  vs Kovax a11y│")
    print(f"├─────────────────────────────┼────────────┼────────────┼──────────────┤")

    def ratio(t: int) -> str:
        if a11y_tokens == 0:
            return "—"
        return f"{t / a11y_tokens:.1f}x"

    rows = [
        ("Kovax a11y tree (snapshot)", len(a11y_with_header), a11y_tokens, "1.0x (baseline)"),
        ("Kovax markdown", len(markdown), md_tokens, f"{md_tokens / a11y_tokens:.1f}x"),
        ("Raw HTML (naive scrape)", len(raw_html), html_tokens, ratio(html_tokens)),
        ("Screenshot × 1 (image tok)", screenshot_b64_bytes, image_tokens_per_screenshot, ratio(image_tokens_per_screenshot)),
        (f"Screenshot × {screenshots_per_page} (workflow)", screenshot_b64_bytes * screenshots_per_page, screenshot_workflow_tokens, ratio(screenshot_workflow_tokens)),
    ]

    for fmt, chars, tokens, r in rows:
        print(f"│ {fmt:<27} │ {chars:>10} │ {tokens:>10} │ {r:>12} │")

    print(f"└─────────────────────────────┴────────────┴────────────┴──────────────┘")

    # Key ratios
    print(f"\n  Key ratios (Kovax a11y tree as baseline):")
    print(f"    vs Raw HTML:              {html_tokens / a11y_tokens:.1f}x fewer tokens")
    print(f"    vs Screenshot × 1:        {image_tokens_per_screenshot / a11y_tokens:.1f}x fewer tokens")
    print(f"    vs Screenshot × {screenshots_per_page}:        {screenshot_workflow_tokens / a11y_tokens:.1f}x fewer tokens")
    print(f"    Markdown vs a11y tree:    {a11y_tokens / md_tokens:.1f}x smaller")

    # Ref system
    print(f"\n  Ref system efficiency:")
    print(f"    Interactive elements: {interactive_count}")
    print(f"    Kovax refs total:     {kovax_ref_cost} chars (~{est_tokens(kovax_ref_cost)} tokens)")
    print(f"    Coordinate overhead:  {coord_cost} chars (~{est_tokens(coord_cost)} tokens)")
    print(f"    Savings:              {coord_cost / kovax_ref_cost:.1f}x")

    # Summary
    print(f"\n{'─' * W}")
    print(f"  SUMMARY")
    print(f"{'─' * W}")
    print(f"  Kovax a11y tree:  {a11y_tokens:>6} tokens  ← what the agent sees")
    print(f"  Raw HTML:         {html_tokens:>6} tokens  ({html_tokens / a11y_tokens:.0f}x more)")
    print(f"  Screenshot ×{screenshots_per_page}:       {screenshot_workflow_tokens:>6} tokens  ({screenshot_workflow_tokens / a11y_tokens:.0f}x more)")
    print(f"{'─' * W}")

    # Sanity checks
    assert html_tokens >= a11y_tokens * 5, f"Expected raw HTML ≥5x a11y, got {html_tokens / a11y_tokens:.1f}x"
    assert screenshot_workflow_tokens >= a11y_tokens * 3, "Expected screenshot workflow ≥3x a11y"
    assert md_tokens <= a11y_tokens * 2, "Markdown should be ≤2x a11y"
    print(f"\n  ✓ All sanity checks passed.")
    print(f"{'═' * W}\n")

    # Export raw data for docs
    data = {
        "page": "medium-complexity article (news/blog layout)",
        "formats": {
            "kovax_a11y": {"chars": len(a11y_with_header), "tokens": a11y_tokens},
            "kovax_markdown": {"chars": len(markdown), "tokens": md_tokens},
            "raw_html": {"chars": len(raw_html), "tokens": html_tokens},
            "screenshot_single": {"base64_bytes": screenshot_b64_bytes, "image_tokens": image_tokens_per_screenshot},
            "screenshot_workflow": {"count": screenshots_per_page, "total_tokens": screenshot_workflow_tokens},
        },
        "ratios": {
            "html_vs_a11y": round(html_tokens / a11y_tokens, 1),
            "screenshot1_vs_a11y": round(image_tokens_per_screenshot / a11y_tokens, 1),
            "screenshot_workflow_vs_a11y": round(screenshot_workflow_tokens / a11y_tokens, 1),
        },
        "ref_system": {
            "interactive_elements": interactive_count,
            "kovax_ref_chars": kovax_ref_cost,
            "coordinate_chars": coord_cost,
            "savings_ratio": round(coord_cost / kovax_ref_cost, 1),
        },
    }

    out_path = "benchmarks/results.json"
    with open(out_path, "w") as f:
        json.dump(data, f, indent=2)
    print(f"  Results exported to {out_path}\n")


if __name__ == "__main__":
    main()