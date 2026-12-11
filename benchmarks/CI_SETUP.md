# CI Benchmark Automation

Automatic updating of benchmark results in README after each CI run.

## How it works

1. **CI job `benchmark`** runs after the main tests pass successfully (`needs: check`)
2. Runs `python benchmarks/update_readme.py`, which:
   - Executes `benchmarks/token_benchmark.py`
   - Generates a results table
   - Updates the `## Results`, `### Key ratios`, `### Ref system efficiency` sections in `benchmarks/README.md`
   - Exports data to `benchmarks/results.json`
3. If files changed and it is a push (not a PR), commits the changes back to the repository

## File structure

```
benchmarks/
├── README.md           # Automatically updated with results
├── results.json        # Structured data (updated automatically)
├── token_benchmark.py  # Main benchmark (run by update_readme.py)
└── update_readme.py    # Script that updates README
```

## Manual run

```bash
# Run benchmark and update README locally
python benchmarks/update_readme.py

# Run benchmark only (without updating README)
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
    - run: git diff --quiet ... # check for changes
    - run: git commit && git push # commit if there are changes
```

**Features:**
- Runs only on push (not on PR), to avoid creating extra commits in PRs
- Uses `[skip ci]` in commit message to avoid triggering CI again
- Requires `permissions: contents: write` for push

## What gets updated in README

Three sections are updated automatically:

1. **## Results** — table with tokens and characters for each format
2. **### Key ratios** — key ratios (5x vs HTML, 12x vs screenshots)
3. **### Ref system efficiency** — savings with the ref system

The rest of the README (methodology, explanations) is not changed.

## Verification

After the first CI run on push:
1. Go to Actions → "Token Efficiency Benchmark" tab
2. Make sure the job passed successfully
3. Check that a commit was created with the message "chore: update benchmark results [skip ci]"
4. Open `benchmarks/README.md` — there should be a fresh date in the Results section

## Troubleshooting

**Benchmark does not run:**
- Check that the `check` job passed successfully (benchmark depends on it)
- Make sure Python 3.11 is available on the runner

**README is not updated:**
- Check job logs — there may be an error in `update_readme.py`
- Make sure `permissions: contents: write` is present in the workflow
- Check that it is a push event (not a PR)

**Commit is not created:**
- Make sure the files actually changed (`git diff`)
- Check that the workflow runs on push, not on PR