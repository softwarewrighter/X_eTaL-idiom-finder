#!/usr/bin/env bash
# The README's screenshot of the finder (images/finder.png), taken in
# headless Chrome from the live page (or the URL given), searching for
# QUERY when one is given (?q=...).
#   scripts/screenshot.sh [URL]
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
url="${1:-https://softwarewrighter.github.io/X_eTaL-idiom-finder/}"
chrome="${CHROME:-/Applications/Google Chrome.app/Contents/MacOS/Google Chrome}"
mkdir -p "$root/images"
"$chrome" --headless=new --disable-gpu --hide-scrollbars --virtual-time-budget=8000 \
  --window-size=1280,860 --screenshot="$root/images/finder.png" "$url" 2>/dev/null
echo "images/finder.png from $url"
