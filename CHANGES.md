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

- 17:54 `chore` Complete step 5 (haskell-idioms); step 6 (array-idioms) is next.
- 17:53 `idiom` Haskell idioms (Saga 1 step 5, inserted at the user's request): 27 everyday Prelude and Data.List idioms written out in X_eTaL, each run and baselined: Take, Drop, First item, Last item, Product, Any (`'| r_/`), All (`'& r_/`), Unique items, Remove items, Right fold (X_eTaL's reduction is foldr1), Left fold (a right fold of the reversed vector, arguments swapped), Repeat a value, Replicate each, Zip with (pairwise arithmetic), Running maximum, Sort by a key (grade and select), Lookup with a default (a missing key's index is one past the end), Count what passes a test, Sum of squares, Arithmetic sequence (`2 * o_ffsets 6`), Sort descending, Palindrome, Split into words (`p_artition`), Flatten (`e_nlist`), Is it empty, Take while and Drop while (an and-scan); Haskell, Rust and Python counterparts (array-language ones come with the next step, run in their interpreters). 80 idioms, 76 verified; 27 new baselines. README, plan (steps 5 and 6 inserted, later ones renumbered).
- 11:44 `chore` Complete step 4 (stats-idioms); step 5 (site) is next.
- 11:44 `idiom` Statistics beside the mean (Saga 1 step 4, inserted at the user's request): Maximum (`'m_ax r_/ v`), Minimum (`'m_in r_/ v`), Median (sorted, the middle one or two items picked with `(1 2 + t_ally v) d_iv 2` and averaged; agrees with X_eTaL-libraries' `st:m_edian`, checked on even and odd counts) and Mode (each distinct item counted with an equality table, `'+ r_/ v '= t_able u`, the first most frequent picked), all on `v := 3 1 4 1 5 9 2 6`; counterparts in all eleven languages for maximum and minimum, in Haskell, Rust and Python for median and mode (the array languages left out rather than written unrun). Category `statistics`; Train: the mean tagged statistics. 53 idioms, 49 verified; 4 new baselines. README, plan (later steps renumbered), docs/catalog.md.
- 11:35 `chore` Complete step 3 (catalog); step 4 (site) is next.
- 11:34 `idiom` The catalog (Saga 1 step 3): `catalog/idioms.xtln`, 49 idioms imported from X_eTaL 915a075's `demos/rosetta/data.xtln` (31) and the mainstream table of `docs/idioms.template.md` (17 more; 13 shared, merged), laid out as the Rosetta data is (`idioms`, `idiomNames`, `languages`, `languageNames`, and the `entry` and `counterparts` tables) and in X_eTaL's canonical `.xtln` form. Each idiom: name, kind, category, tags, summary, input, X_eTaL, output, type, source, status, reason; counterparts in BQN, C++, GNU APL, Haskell, J, Java, JavaScript, ngn/k, Python, Rust and Uiua (Haskell written here for every idiom, Rust and Python where X_eTaL's tables had none). The Rosetta X_eTaL cells that wrote user functions as `f_` are written runnable (`u:f_`); idioms without an example got one (Self-reference as a factorial calling itself). 45 verified (run; the 17 outputs Rosetta records agree), 3 shown (file and line input and output), 1 not applicable (pattern matching, with the reason). `scripts/catalog.py` (check, run, ids, self-test), `scripts/test-catalog.sh` (reg-rs over `catalog/tests`, 45 baselines), in the gate; `just test`, `bless`, `idiom`, `catalog`; `docs/catalog.md`; scope, README, plan, CLAUDE.md updated.
- 11:14 `chore` Complete step 2 (tooling); step 3 (catalog) is next.
- 11:14 `build` Tooling (Saga 1 step 2): X_eTaL pinned at 915a075 (`XETAL_COMMIT`) and X_eTaL-libraries at 1f4cb9d (`LIBRARIES_COMMIT`), the newest pushed commits; every X_eTaL-libraries library (40 `.xtl` and `.xtlm` files) type-checks with that xetal (X_eTaL-libraries itself pins X_eTaL c908ffe). From X_eTaL-algorithms: `scripts/xetal.sh` and `scripts/libraries.sh` (clones in `work/`, not tracked), `scripts/check-warnings.sh`, `scripts/toolchain-bump.sh`, `scripts/check-spelling.py` (uv), `rust-toolchain.toml` (Rust 1.100.1, as X_eTaL), `.cargo/config.toml`, `docs/toolchain.md`. New: `scripts/xt` (xetal with the libraries on `XETAL_PATH`), `scripts/gate.sh` (pins, xetal evaluates, warnings, spelling, markdown), the `justfile` (xetal, libraries, versions, eval, spelling, gate, status, plan, warnings, toolchain-bump), `docs/xetal-asks.md`. README build section and status, CLAUDE.md, plan updated; the blank line between the previous two entries removed.
- 11:11 `chore` Complete step 1 (bootstrap); step 2 (tooling) is next.
- 11:11 `docs` Bootstrap (Saga 1 step 1): `CLAUDE.md` with the agentrail briefing applied (`agentrail instructions apply`, profile default) and this repository's rules, `AGENTS.md` a link to it; `COPYRIGHT` and `LICENSE` (MIT) as in the sibling X_eTaL repositories; the README (overview, status, build, copyright, license); `docs/scope.md` (expression and macro idioms, the sources from APL, J, BQN, K, Haskell, Rust, PL/M, HLASM and Lisp/Scheme, the `.xtln` catalog, searching and running in the browser); `docs/plan.md` (Saga 1); `.gitignore`; port 8493.

## 2026-12-03

- `chore` First commit: an empty README.
