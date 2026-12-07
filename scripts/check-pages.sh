#!/usr/bin/env bash
# pages/ is what a fresh build makes (scripts/build-pages.sh): the
# committed site matches the catalog, the page source and the pins.
#   scripts/check-pages.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
tmp="$(mktemp -d)"; trap 'rm -rf "$tmp"' EXIT
"$root/scripts/build-pages.sh" "$tmp" >/dev/null
if ! diff -r "$tmp" "$root/pages" >/dev/null; then
  diff -r "$tmp" "$root/pages" | head -20
  echo "FAIL: pages/ is stale: run just pages and commit it" >&2
  exit 1
fi
echo "ok: pages/ is current"
