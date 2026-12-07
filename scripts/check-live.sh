#!/usr/bin/env bash
# The published finder in headless Chrome: it loads its catalog and
# shows every idiom (the count line reads "N of N idioms", N the
# catalog's count). Run after a deploy (the push that changed pages/).
#   scripts/check-live.sh [URL]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
url="${1:-https://softwarewrighter.github.io/X_eTaL-idiom-finder/}"
chrome="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
n="$(uv run --no-project python3 -c "import json,sys; print(len(json.load(open(sys.argv[1]))['idioms']))" "$root/pages/catalog.json")"
dom="$("$chrome" --headless=new --disable-gpu --virtual-time-budget=8000 --dump-dom "$url" 2>/dev/null)"
if grep -q "<div id=\"count\">$n of $n idioms" <<<"$dom"; then
  echo "ok: $url shows all $n idioms"
else
  echo "FAIL: $url does not show $n of $n idioms" >&2
  grep -o '<div id="count">[^<]*' <<<"$dom" >&2 || true
  exit 1
fi
