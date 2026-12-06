# Changes

Every commit, newest first, grouped by day. Times are Pacific, as
committed.

Categories: `feat` new capability, `fix` a bug or wrong behavior,
`refactor` structure without behavior change, `test` tests only,
`build` build and tooling, `idiom` a catalog entry or a change to one,
`docs` documentation, `plan` saga planning and reordering, `chore`
agentrail bookkeeping (step complete, saga archive), `vendor` a move
of the pinned X_eTaL or X_eTaL-libraries.

## 2026-12-06

- 11:14 `chore` Complete step 2 (tooling); step 3 (catalog) is next.
- 11:14 `build` Tooling (Saga 1 step 2): X_eTaL pinned at 915a075 (`XETAL_COMMIT`) and X_eTaL-libraries at 1f4cb9d (`LIBRARIES_COMMIT`), the newest pushed commits; every X_eTaL-libraries library (40 `.xtl` and `.xtlm` files) type-checks with that xetal (X_eTaL-libraries itself pins X_eTaL c908ffe). From X_eTaL-algorithms: `scripts/xetal.sh` and `scripts/libraries.sh` (clones in `work/`, not tracked), `scripts/check-warnings.sh`, `scripts/toolchain-bump.sh`, `scripts/check-spelling.py` (uv), `rust-toolchain.toml` (Rust 1.100.1, as X_eTaL), `.cargo/config.toml`, `docs/toolchain.md`. New: `scripts/xt` (xetal with the libraries on `XETAL_PATH`), `scripts/gate.sh` (pins, xetal evaluates, warnings, spelling, markdown), the `justfile` (xetal, libraries, versions, eval, spelling, gate, status, plan, warnings, toolchain-bump), `docs/xetal-asks.md`. README build section and status, CLAUDE.md, plan updated; the blank line between the previous two entries removed.
- 11:11 `chore` Complete step 1 (bootstrap); step 2 (tooling) is next.
- 11:11 `docs` Bootstrap (Saga 1 step 1): `CLAUDE.md` with the agentrail briefing applied (`agentrail instructions apply`, profile default) and this repository's rules, `AGENTS.md` a link to it; `COPYRIGHT` and `LICENSE` (MIT) as in the sibling X_eTaL repositories; the README (overview, status, build, copyright, license); `docs/scope.md` (expression and macro idioms, the sources from APL, J, BQN, K, Haskell, Rust, PL/M, HLASM and Lisp/Scheme, the `.xtln` catalog, searching and running in the browser); `docs/plan.md` (Saga 1); `.gitignore`; port 8493.

## 2026-12-03

- `chore` First commit: an empty README.
