#!/usr/bin/env bash
# Load the finder in headless Chrome and check that its WebAssembly ran
# X_eTaL: the page lists every idiom ("N of N idioms"), and every
# verified idiom's card shows the output the catalog recorded ("as
# recorded" V times) with no run failing. Without a URL, pages/ is
# served as GitHub Pages serves it (under /X_eTaL-idiom-finder/);
# scripts/check-live.sh passes the live URL. DUMP=file keeps the DOM.
#   scripts/browser-check.sh [URL]
set -euo pipefail
trap 'echo "browser-check: FAIL: line $LINENO: $BASH_COMMAND (exit $?)" >&2' ERR
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
chrome="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
[ -x "$chrome" ] || { echo "browser-check: no Chrome at $chrome (set CHROME)" >&2; exit 1; }
url="${1:-}"
tmp="$(mktemp -d)"; server=""
cleanup() { [ -z "$server" ] || { kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true; }; rm -rf "$tmp"; }
trap cleanup EXIT
if [ -z "$url" ]; then
  [ -f "$root/pages/index.html" ] || { echo "browser-check: no pages/ (just pages)" >&2; exit 1; }
  mkdir -p "$tmp/site"; ln -s "$root/pages" "$tmp/site/X_eTaL-idiom-finder"
  port="$(uv run --no-project python3 -c 'import socket; s=socket.socket(); s.bind(("127.0.0.1", 0)); print(s.getsockname()[1])')"
  uv run --no-project python3 -m http.server "$port" --bind 127.0.0.1 --directory "$tmp/site" >/dev/null 2>&1 &
  server=$!
  for _ in $(seq 1 50); do curl -s -o /dev/null "http://127.0.0.1:$port/" && break; sleep 0.1; done
  url="http://127.0.0.1:$port/X_eTaL-idiom-finder/"
fi
read -r n v < <(uv run --no-project python3 -c '
import json, sys
d = json.load(open(sys.argv[1]))
print(len(d["idioms"]), sum(1 for f in d["entry"].values() if f.get("status") == "verified"))' "$root/pages/catalog.json")
"$chrome" --headless=new --disable-gpu --no-first-run --no-default-browser-check \
  --user-data-dir="$tmp/profile" --virtual-time-budget=15000 --dump-dom "$url" >"$tmp/dom" 2>/dev/null
[ -z "${DUMP:-}" ] || cp "$tmp/dom" "$DUMP"
fail=0
grep -q "$n of $n idioms" "$tmp/dom" || { echo "FAIL: the page does not list $n of $n idioms"; fail=1; }
ok="$({ grep -o 'as recorded' "$tmp/dom" || true; } | wc -l | tr -d ' ')"
[ "$ok" = "$v" ] || { echo "FAIL: $ok of $v verified idioms show their recorded output"; fail=1; }
errs="$({ grep -o 'class="out err"' "$tmp/dom" || true; } | wc -l | tr -d ' ')"
[ "$errs" = 0 ] || { echo "FAIL: $errs runs failed"; fail=1; }
[ $fail = 0 ] && echo "ok: $url: $n idioms, all $v verified idioms run in the browser as recorded"
exit $fail
