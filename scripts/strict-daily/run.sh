#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${OUT:=$(mktemp -d)}"
mkdir -p "$OUT"
export OUT
lean --version | grep 'version 4.36.0,'
node --version
node test.mjs
python3 browser.py
cmp "$OUT/Original.lean" ../../replays/perm.lean
for good in Original Changed; do
  lean "$OUT/$good.lean"
  echo "Lean accepted $good"
done
if lean "$OUT/Stale.lean" > "$OUT/stale.log" 2>&1; then
  echo 'Unexpected acceptance of stale report' >&2
  exit 1
fi
grep -q 'is false' "$OUT/stale.log"
echo "Lean rejected stale report. Results in $OUT"
