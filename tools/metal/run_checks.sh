#!/bin/sh
# Build and run every Metal check against the built maph binary: run_checks.sh <path-to-maph>
# The missing _OK lines (the map of what is left) are in docs/dd-gpu-map.md
set -e
MAPH="${1:?usage: run_checks.sh <path-to-maph>}"
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="$(mktemp -d)"
for name in limbs_check row_signs_check combine_check gcd_check divide_check row_dots_check oracle_check pair_check adj_check step_check sweep_check; do
  swiftc -O "$HERE/$name.swift" -o "$OUT/$name" 2>/dev/null
  if [ "$name" != limbs_check ] && [ "$name" != row_signs_check ] && [ "$name" != combine_check ] && [ "$name" != gcd_check ] && [ "$name" != divide_check ]; then "$OUT/$name" "$MAPH" "$HERE" | tail -2; else "$OUT/$name" "$MAPH" | tail -2; fi
done
if [ -n "$METAL_CHECK_DIR" ]; then
  "$HERE/../metal/grid_check" "$METAL_CHECK_DIR" 2>/dev/null || true
fi
