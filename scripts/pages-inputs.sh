#!/usr/bin/env bash
# A fingerprint of what pages/ is built from: the site's sources, the
# catalog, the pins and the build script (contents, not times). Written
# by scripts/build-pages.sh into pages/INPUTS; scripts/check-pages.sh
# compares it, so the gate knows pages/ is current without a rebuild
# (a build's file names and footer differ each time).
#   scripts/pages-inputs.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
{ find site -type f -not -path 'site/target/*' | LC_ALL=C sort
  echo catalog/idioms.xtln XETAL_COMMIT LIBRARIES_COMMIT rust-toolchain.toml .cargo/config.toml scripts/build-pages.sh | tr ' ' '\n'
} | while read -r f; do printf '%s ' "$f"; shasum -a 256 < "$f" | cut -d' ' -f1; done | shasum -a 256 | cut -d' ' -f1
