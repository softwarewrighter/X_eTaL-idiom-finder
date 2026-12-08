#!/usr/bin/env bash
# pages/ is current: built from the site, catalog and pins as they are
# now (pages/INPUTS matches scripts/pages-inputs.sh). If not: just pages,
# and commit pages/.
#   scripts/check-pages.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
want="$("$root/scripts/pages-inputs.sh")"
have="$(cat "$root/pages/INPUTS" 2>/dev/null || true)"
if [ "$want" != "$have" ]; then
  echo "FAIL: pages/ is stale (built from other inputs): run just pages and commit it" >&2
  exit 1
fi
echo "ok: pages/ is current"
