#!/usr/bin/env bash
# Test the idiom catalog: scripts/catalog.py check (the catalog's rules,
# every verified idiom run with its output and type compared, the
# canonical .xtln form), then reg-rs over catalog/tests, its data
# directory (REG_RS_DATA_DIR): ID.rgt for each verified idiom runs
# scripts/catalog.py run ID (its program, output and type). A baseline
# missing, or left over from an idiom that is gone, fails.
# XETAL_BLESS=1 creates missing baselines and rebases the rest (review
# the diff!).
#   scripts/test-catalog.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
command -v reg-rs >/dev/null || { echo "test-catalog: reg-rs not found on PATH" >&2; exit 127; }
"$root/scripts/xetal.sh" >/dev/null 2>&1 || { "$root/scripts/xetal.sh"; exit 1; }
[ -d "$root/work/libraries/libs" ] || "$root/scripts/libraries.sh" >/dev/null
"$root/scripts/catalog.py" --self-test
"$root/scripts/catalog.py" check
bless="${XETAL_BLESS:-}"
ids=()
while IFS= read -r id; do ids+=("$id"); done < <("$root/scripts/catalog.py" ids)
tests="$root/catalog/tests"
mkdir -p "$tests"
export REG_RS_DATA_DIR="$tests"
cd "$tests"
fail=0
for id in "${ids[@]}"; do
  cmd="../../scripts/catalog.py run $id"
  if [ ! -f "$id.rgt" ]; then
    if [ "$bless" = 1 ]; then rm -f "$id".tdb*; reg-rs create -t "$id" -c "$cmd" >/dev/null; echo "created: $id"
    else echo "FAIL: $id: no baseline $id.rgt (XETAL_BLESS=1 to create)"; fail=1; fi
  elif ! grep -qF "command = \"$cmd\"" "$id.rgt"; then
    echo "FAIL: $id: $id.rgt does not run '$cmd'"; fail=1
  fi
done
for r in *.rgt; do
  [ -e "$r" ] || continue
  t="${r%.rgt}"
  printf '%s\n' "${ids[@]}" | grep -qx "$t" || { echo "FAIL: $t: $r has no verified idiom (remove it)"; fail=1; }
done
if [ "$bless" = 1 ]; then
  reg-rs run -q -p .rgt >/dev/null 2>&1 || true
  reg-rs rebase -p .rgt >/dev/null 2>&1
  echo "blessed: catalog/tests"
elif reg-rs run -q -p .rgt >/dev/null 2>&1; then
  echo "ok: catalog baselines ($(ls *.rgt | wc -l | tr -d ' '))"
else
  echo "FAIL: catalog baselines"; reg-rs run -vv -p .rgt || true; fail=1
fi
exit $fail
