#!/usr/bin/env bash
# Build the live site into pages/ (committed on main; a push deploys it
# through .github/workflows/pages.yml): site/, the Yew app on
# WebAssembly running the pinned X_eTaL, built by trunk with the GitHub
# Pages base path; pages/catalog.json, the catalog through the .xtln
# reader (xetal data --json), for anyone who wants the data; and
# pages/INPUTS, the fingerprint scripts/check-pages.sh checks.
#   scripts/build-pages.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
scripts/xetal.sh >/dev/null 2>&1 || { scripts/xetal.sh; exit 1; }
command -v trunk >/dev/null || { echo "build-pages: trunk not found (cargo install trunk)" >&2; exit 127; }
rm -rf pages; mkdir -p pages
(cd site && trunk build --release --public-url /X_eTaL-idiom-finder/ --dist ../pages >/dev/null)
bin/xetal data --json catalog/idioms.xtln > pages/catalog.json
scripts/pages-inputs.sh > pages/INPUTS
touch pages/.nojekyll
echo "pages: built ($(ls pages | tr '\n' ' '))"
