# X_eTaL-idiom-finder tasks. Recipes call scripts/*.sh, which hold the
# logic and work without just too. `just` alone lists the recipes.

set positional-arguments

# List the recipes
default:
    @just --list

# Get and build xetal at the known-good commit (XETAL_COMMIT): work/xetal, bin/xetal
xetal:
    scripts/xetal.sh

# Get X_eTaL-libraries at the known-good commit (LIBRARIES_COMMIT): work/libraries
libraries:
    scripts/libraries.sh

# The known-good X_eTaL and X_eTaL-libraries: the pins and the binary's version
versions: xetal
    @echo "X_eTaL            $(cat XETAL_COMMIT)"
    @echo "X_eTaL-libraries  $(cat LIBRARIES_COMMIT)"
    @bin/xetal --version | head -1

# Evaluate an expression with the known-good xetal, every library on XETAL_PATH: just eval "'+ r_/ 1 2 3"
eval expr:
    @scripts/xt eval --ascii -e "$1"

# Check the catalog and run every idiom: its rules, outputs and types, canonical form, reg-rs baselines (catalog/tests)
test:
    scripts/test-catalog.sh

# Create missing baselines and accept new output (review the diff!)
bless:
    XETAL_BLESS=1 scripts/test-catalog.sh

# Run one idiom with the pinned xetal: its program, output and type: just idiom sum
idiom id:
    @scripts/catalog.py run "$1"

# The catalog as JSON, through the .xtln reader
catalog:
    @bin/xetal data --json catalog/idioms.xtln

# Build the live site into pages/ (Yew on WebAssembly; committed, a push to main deploys it)
pages:
    scripts/build-pages.sh

# pages/ is what a fresh build makes (in the gate)
check-pages:
    scripts/check-pages.sh

# Serve the finder locally, rebuilt on change: http://127.0.0.1:8493/ (this repository's port)
serve port="8493":
    cd site && trunk serve --release --port {{port}} --address 127.0.0.1

# The site's model tests, natively: every verified idiom run by the pinned xetal-play as recorded
test-site:
    cd site && cargo test -q

# Load the built pages/ in headless Chrome: every verified idiom runs in the browser as recorded
browser-check:
    scripts/browser-check.sh

# The published finder in headless Chrome: all its idioms show (after a deploy)
check-live *url:
    scripts/check-live.sh {{url}}

# The README's screenshot (images/finder.png) from the live page
screenshot *url:
    scripts/screenshot.sh {{url}}

# American spellings only: every tracked file we own, British forms flagged
spelling:
    @scripts/check-spelling.py

# The full pre-commit gate
gate:
    scripts/gate.sh

# Show the agentrail saga state and the current step
status:
    agentrail status

# Show the plan
plan:
    @cat docs/plan.md

# The never-deferred checks: no build warning and clippy -D warnings, every Cargo workspace or those under the directories named (docs/toolchain.md)
warnings *dirs:
    scripts/check-warnings.sh {{dirs}}

# After rustup update: move rust-toolchain.toml to the new stable (or VERSION) and run the warning check
toolchain-bump *version:
    scripts/toolchain-bump.sh {{version}}
