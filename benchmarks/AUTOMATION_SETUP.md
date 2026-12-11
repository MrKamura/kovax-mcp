# Benchmark Automation — Final Setup

Complete setup for automatic updating of benchmark results across all project files.

## What gets updated automatically

After each CI run on push, **4 files** are updated:

1. **`benchmarks/README.md`** — full results table + methodology
2. **`benchmarks/results.json`** — structured data
3. **`README.md`** — "Token Efficiency" section (brief table)
4. **`docs-site/index.html`** — "⚡ Token Efficiency" section on the landing page

## How it works

```
Push → CI check → CI benchmark job
                      ↓
              python benchmarks/update_readme.py
                      ↓
              Updates 4 files
                      ↓
              git diff → changes detected?
                      ↓
              git commit + push
```

## File structure

```
.github/workflows/
└── ci.yml                 # CI job "benchmark" runs update_readme.py

benchmarks/
├── README.md              # Full results (updated by CI)
├── results.json           # Data (updated by CI)
├── token_benchmark.py     # Main benchmark
├── update_readme.py       # Script that updates all files
└── CI_SETUP.md            # Documentation

README.md                  # "Token Efficiency" section (updated by CI)
docs-site/index.html       # Landing page section (updated by CI)
```

## Markers for auto-update

### README.md
```markdown
<!-- BENCHMARK_RESULTS_START -->
*Auto-updated by CI*

| Format | Tokens | vs Kovax a11y |
|--------|-------:|--------------:|
| ...    | ...    | ...           |
<!-- BENCHMARK_RESULTS_END -->
```

### docs-site/index.html
```html
<!-- BENCHMARK_RESULTS_START -->
<div class="benchmark-table">
  <table>
    ...
  </table>
</div>
<p class="benchmark-note">Auto-updated by CI · ...</p>
<!-- BENCHMARK_RESULTS_END -->
```

### benchmarks/README.md
Three sections are updated:
- `## Results` — table with tokens
- `### Key ratios` — ratios
- `### Ref system efficiency` — savings with refs

## Manual run

```bash
# Update all files locally
python benchmarks/update_readme.py

# Run benchmark only (without updating files)
python benchmarks/token_benchmark.py
```

## CI Workflow

File: `.github/workflows/ci.yml`

```yaml
benchmark:
  name: Token Efficiency Benchmark
  runs-on: ubuntu-latest
  needs: check
  permissions:
    contents: write
  steps:
    - uses: actions/checkout@v5
    - uses: actions/setup-python@v5
    - run: python benchmarks/update_readme.py
    - run: git diff --quiet ... # check for changes in 4 files
    - run: git commit && git push # commit if there are changes
```

**Features:**
- Runs after successful tests (`needs: check`)
- Only on push (not on PR), to avoid creating commits in PRs
- Uses `[skip ci]` in commit message
- Requires `permissions: contents: write`

## Verification after first run

1. Go to **Actions** → **"Token Efficiency Benchmark"** tab
2. Make sure the job passed successfully
3. Check the commit: `chore: update benchmark results [skip ci]`
4. Open the files and verify that data has been updated:
   - `benchmarks/README.md` — fresh date in the Results section
   - `README.md` — table in the Token Efficiency section
   - `docs-site/index.html` — table on the landing page
   - `benchmarks/results.json` — fresh data

## What is displayed

### Brief table (README + landing page)
| Format | Tokens | vs Kovax a11y |
|--------|-------:|--------------:|
| Kovax a11y tree | 495 | 1.0x (baseline) |
| Kovax markdown | 138 | 0.3x |
| Raw HTML | 2,496 | 5.0x |
| Screenshot × 3 (workflow) | 6,000 | **12.1x** |

### Full table (benchmarks/README.md)
Includes chars, tokens, all formats, key ratios, ref system efficiency.

## Troubleshooting

**Files are not updated:**
- Check CI job logs — there may be an error in `update_readme.py`
- Make sure the markers `<!-- BENCHMARK_RESULTS_START -->` and `<!-- BENCHMARK_RESULTS_END -->` are in place
- Check that it is a push event (not a PR)

**Landing page is not updated:**
- Check that `docs-site/index.html` has a section with the markers
- Make sure CSS classes `.benchmark-table`, `.benchmark-section` are defined

**Commit is not created:**
- Check `git diff` locally — there may be changes
- Make sure the workflow runs on push to main/master
- Check permissions: `contents: write` in the workflow