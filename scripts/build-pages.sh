#!/usr/bin/env bash
# Build the live site into pages/ (committed on main; a push deploys it
# through .github/workflows/pages.yml): static/index.html with the
# catalog's counts and the pins filled in, and pages/catalog.json, the
# catalog through the .xtln reader (xetal data --json).
#   scripts/build-pages.sh [DIR]   # default pages/
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
out="${1:-$root/pages}"
"$root/scripts/xetal.sh" >/dev/null 2>&1 || { "$root/scripts/xetal.sh"; exit 1; }
mkdir -p "$out"
"$root/bin/xetal" data --json "$root/catalog/idioms.xtln" > "$out/catalog.json"
read -r count verified < <(uv run --no-project python3 - "$out/catalog.json" <<'PY'
import json, sys
d = json.load(open(sys.argv[1]))
print(len(d["idioms"]), sum(1 for f in d["entry"].values() if f.get("status") == "verified"))
PY
)
sed -e "s/@@COUNT@@/$count/" -e "s/@@VERIFIED@@/$verified/" \
    -e "s/@@XETAL@@/$(cut -c1-7 "$root/XETAL_COMMIT")/" -e "s/@@LIBRARIES@@/$(cut -c1-7 "$root/LIBRARIES_COMMIT")/" \
    "$root/static/index.html" > "$out/index.html"
touch "$out/.nojekyll"
echo "pages: $out ($count idioms, $verified verified)"
