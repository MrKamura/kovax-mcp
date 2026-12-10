#!/bin/bash
# Download latest CI build artifacts from GitHub Actions
# Usage: ./scripts/download-ci-build.sh

set -e

REPO="MrKamura/kovax-mcp"
OUTPUT_DIR="./target/ci-builds"

echo "Fetching latest workflow runs..."
RUNS=$(gh run list --repo "$REPO" --limit 1 --json databaseId,status,conclusion)

RUN_ID=$(echo "$RUNS" | jq -r '.[0].databaseId')
STATUS=$(echo "$RUNS" | jq -r '.[0].status')
CONCLUSION=$(echo "$RUNS" | jq -r '.[0].conclusion')

echo "Latest run: #$RUN_ID (status: $STATUS, conclusion: $CONCLUSION)"

if [ "$STATUS" != "completed" ]; then
    echo "Workflow is still running. Check: https://github.com/$REPO/actions"
    exit 1
fi

if [ "$CONCLUSION" != "success" ]; then
    echo "Workflow failed. Check logs: https://github.com/$REPO/actions/runs/$RUN_ID"
    exit 1
fi

echo "Downloading artifacts..."
mkdir -p "$OUTPUT_DIR"
gh run download "$RUN_ID" --repo "$REPO" --dir "$OUTPUT_DIR"

echo "Artifacts downloaded to $OUTPUT_DIR:"
ls -lh "$OUTPUT_DIR"

echo ""
echo "To use in Zed, update your settings.json:"
echo '  "context_servers": {'
echo '    "kovax": {'
if [ -f "$OUTPUT_DIR/kovax-mcp-windows-x86_64.exe" ]; then
    echo "      \"command\": \"$OUTPUT_DIR/kovax-mcp-windows-x86_64.exe\","
elif [ -f "$OUTPUT_DIR/kovax-mcp-linux-x86_64" ]; then
    echo "      \"command\": \"$OUTPUT_DIR/kovax-mcp-linux-x86_64\","
fi
echo '      "env": { "KOVAX_BACKEND": "stub" }'
echo '    }'
echo '  }'