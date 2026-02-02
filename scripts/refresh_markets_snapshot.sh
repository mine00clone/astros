#!/usr/bin/env bash
set -euo pipefail

ROOT_DIR=$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)
MANUAL_FILE="$ROOT_DIR/config/markets/snapshot.manual.json"
OUT_FILE="$ROOT_DIR/config/markets/snapshot.json"

if [[ ! -f "$MANUAL_FILE" ]]; then
  echo "snapshot.manual.json not found: $MANUAL_FILE" >&2
  echo "Create it after inspecting raw responses." >&2
  exit 1
fi

cp "$MANUAL_FILE" "$OUT_FILE"

if command -v jq >/dev/null 2>&1; then
  jq . "$OUT_FILE" >/dev/null
fi

echo "Updated $OUT_FILE"
