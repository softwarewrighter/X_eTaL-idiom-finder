#!/usr/bin/env bash
# The published finder in headless Chrome (after the push that changed
# pages/ has deployed): the same checks as scripts/browser-check.sh.
#   scripts/check-live.sh [URL]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
exec "$root/scripts/browser-check.sh" "${1:-https://softwarewrighter.github.io/X_eTaL-idiom-finder/}"
