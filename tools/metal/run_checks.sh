#!/bin/sh
# Build and run every Metal check against the built maph binary: run_checks.sh <path-to-maph>
# The missing _OK lines (the map of what is left) are in docs/dd-gpu-map.md
set -e
MAPH="${1:?usage: run_checks.sh <path-to-maph>}"
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$(mktemp -d)"
for name in limbs_check row_signs_check combine_check gcd_check divide_check; do
  swiftc -O "$HERE/$name.swift" -o "$OUT/$name" 2>/dev/null
  "$OUT/$name" "$MAPH" | tail -2
done
if [ -n "$METAL_CHECK_DIR" ]; then
  "$HERE/../metal/grid_check" "$METAL_CHECK_DIR" 2>/dev/null || true
fi
