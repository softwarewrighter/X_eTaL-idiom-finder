#!/usr/bin/env bash
# The pre-commit gate: the known-good X_eTaL and X_eTaL-libraries, the
# catalog (scripts/test-catalog.sh: its rules, every idiom run, reg-rs
# baselines), the never-deferred warning checks
# (scripts/check-warnings.sh), American spellings, then ASCII-only
# markdown for the docs we own. The site joins it when it lands.
#   scripts/gate.sh
set -euo pipefail
# A failing command is named, never a silent exit (set -e alone says nothing).
trap 'echo "gate: FAIL: line $LINENO: $BASH_COMMAND (exit $?)" >&2' ERR
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$root"
"$root/scripts/xetal.sh" >/dev/null 2>&1 || { "$root/scripts/xetal.sh"; exit 1; }
"$root/scripts/libraries.sh" >/dev/null
echo "ok: xetal $(cut -c1-7 XETAL_COMMIT), libraries $(cut -c1-7 LIBRARIES_COMMIT)"
[ "$("$root/scripts/xt" eval --ascii -e "'+ r_/ 1 2 3")" = 6 ] || { echo "FAIL: xetal does not evaluate"; exit 1; }
echo "ok: xetal evaluates"
"$root/scripts/test-catalog.sh"
"$root/scripts/check-pages.sh"
(cd "$root/site" && cargo test -q 2>&1 | grep -E "^test result|FAILED|panicked" ; exit "${PIPESTATUS[0]}")
"$root/scripts/browser-check.sh"
"$root/scripts/check-warnings.sh" >/dev/null || { "$root/scripts/check-warnings.sh"; exit 1; }
echo "ok: no warnings"
"$root/scripts/check-spelling.py" --self-test
"$root/scripts/check-spelling.py"
md=(README.md CHANGES.md)
for f in docs/*.md; do [ -e "$f" ] && md+=("$f"); done
for f in "${md[@]}"; do sw-markdown-checker -f "$f" >/dev/null || { sw-markdown-checker -f "$f"; exit 1; }; done
echo "ok: markdown (${#md[@]} files)"
echo "gate: ok"
