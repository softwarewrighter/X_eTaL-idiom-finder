# Plan

What the idiom finder is and is not: [`scope.md`](scope.md). This page
is the order of the work: sagas and their steps, tracked with
agentrail (`agentrail status`, `agentrail next`).

## Saga 1: foundations (`idiom-finder-foundations`)

From an empty repository to a published finder over the idioms X_eTaL
already documents, every one run by the pinned X_eTaL.

1. **bootstrap.** The process and the scope: `CLAUDE.md` (the
   agentrail briefing, applied, and this repository's rules),
   `AGENTS.md` a link to it, `COPYRIGHT` and `LICENSE` as in the
   sibling repositories, the README (intro, overview, status, build,
   copyright, license), `docs/scope.md`, this plan, `CHANGES.md`,
   `.gitignore`. Done.
2. **tooling.** Pins and tasks as in X_eTaL-algorithms: `XETAL_COMMIT`
   and `LIBRARIES_COMMIT` (the newest pushed commits), `scripts/xetal.sh`
   and `scripts/libraries.sh` cloning into `work/`, the `justfile`
   (`xetal`, `libraries`, `versions`, `eval`, `gate`, `warnings`,
   `spelling`, `status`), `rust-toolchain.toml`, the gate (spelling,
   markdown, warnings), `docs/xetal-asks.md`. Done: X_eTaL 915a075,
   X_eTaL-libraries 1f4cb9d (every library type-checks with that
   xetal; X_eTaL-libraries itself pins X_eTaL c908ffe).
3. **catalog.** `catalog/idioms.xtln`, its layout settled against what
   `.xtln` reads and writes; the first entries imported from X_eTaL's
   `docs/idioms.md` and `demos/rosetta/data.xtln` (with their
   counterparts), each run by the pinned `xetal` and checked by reg-rs
   (output and type baselines); `just test`, `just bless`. Done: 49
   idioms (45 verified, 3 shown, 1 not applicable), Haskell
   counterparts for all, Rust and Python where X_eTaL's tables had
   none; the file in X_eTaL's canonical form; docs/catalog.md. The
   example's type is the type of its result (`Int`), not yet the
   idiom's function type that search by type will want.
4. **stats-idioms.** (Inserted at the user's request.) Maximum,
   minimum, median and mode beside the mean, written out in X_eTaL;
   counterparts in every language for maximum and minimum, in Haskell,
   Rust and Python for median and mode. Done: 53 idioms, 49 verified.
5. **haskell-idioms.** (Inserted at the user's request.) Everyday
   Haskell (Prelude and Data.List) idioms X_eTaL says easily, with
   Haskell, Rust and Python counterparts. Done: 27 idioms (take, drop,
   first and last item, product, any, all, unique, remove items, right
   and left folds, repeat a value, replicate each, zip with, running
   maximum, sort by a key, lookup with a default, count what passes a
   test, sum of squares, arithmetic sequence, sort descending,
   palindrome, split into words, flatten, is it empty, take and drop
   while); 80 idioms, 76 verified.
6. **array-idioms.** (Inserted at the user's request.) Classic APL,
   APL2, BQN, J and K idioms X_eTaL says easily, every array-language
   counterpart run in its own interpreter. Done: 22 idioms (count
   occurrences, unique mask, frequencies, position of the maximum, is it
   sorted, factorial, primes by a divisor table, identity matrix, digits
   in a base and back, moving sum, count vowels, remove blanks, remove
   leading blanks, ranks, column and row sums, mask from positions, sum
   of digits, run lengths, collapse runs, matrix product); their 100
   APL, J, BQN, ngn/k and Uiua cells run in GNU APL, J, CBQN, ngn/k and
   Uiua (through ../compare-idioms/scripts/runtimes.sh) on the X_eTaL
   example's input, every one agreeing (positions from 0 outside APL);
   102 idioms, 98 verified. The run was by hand: checking those cells
   in the gate (a runner over the catalog, the runtimes optional) is a
   later step.
7. **problem-idioms.** (Inserted at the user's request.) Idioms from
   array-language solutions to LeetCode and Advent of Code problems, as
   code_report solves them; small invented inputs, never puzzle inputs.
   Done: 18 (LeetCode 1480, 1672, 1431, 771, 485, 1512, 1351, 1822,
   1281, 1470, 1365, 1913; Advent of Code 2020 day 1, 2021 day 1 and
   its window sums, 2022 day 1 and its top three, 2022 day 6); their 74
   APL, J, BQN, ngn/k and Uiua cells run and agreeing; 120 idioms, 116
   verified.
8. **publish-now.** (The user: publish the current version as soon as
   possible, more later.) Done: the catalog live as a static page
   (static/index.html, search and cards), pages/ built by `just pages`
   and committed on main, deployed by `.github/workflows/pages.yml`
   (GitHub Pages set to deploy from Actions by the user); `just
   check-pages` in the gate, `just check-live`, `just screenshot`; the
   README's live link and screenshot near the top. Live at
   https://softwarewrighter.github.io/X_eTaL-idiom-finder/.
9. **site.** The finder's first page: `site/`, Rust/Yew on WebAssembly
   with the pinned `xetal-play`; the catalog compiled in, search by
   words, a card per idiom running its X_eTaL in the browser, editable;
   `just pages`, `just serve` (port 8493), `just browser-check`, in the
   gate. Done: `site/` (Yew 0.21, the pinned xetal-play and xetal-grid,
   the catalog compiled in by build.rs through `xetal data --json`);
   search by words with `?q=` kept in the URL; every verified idiom run
   in the browser on load and checked against its recorded output (a
   box compared in ASCII), its type from the checker; each card
   editable, Run, Ctrl or Cmd + Enter, Reset; X_eTaL's errors shown.
   `just test-site` (all 116 verified idioms run by xetal-play with
   their recorded outputs and types), `just browser-check` (headless
   Chrome: 116 of 116 as recorded, no failed run), `just check-pages`
   by an input fingerprint (pages/INPUTS); all in the gate. Deployed.
10. **publish.** The site deployed the way publish-now deploys
   (`pages/` committed, the Actions workflow), `just check-live`, the
   README's screenshot retaken.
11. **release.** README status, plan review, Saga 2's steps, archive.
   Also: a runner for the array-language counterparts in the gate (the
   runtimes optional), as the cells were run by hand in steps 6 and 7.

## Later sagas (outline, not yet steps)

- **Array idioms:** the FinnAPL library, J Phrases, BQNcrate and the K
  idioms, translated or marked not applicable with reasons, using
  `../compare-idioms`' agreement results; search by a phrase you know.
- **Haskell and Rust idioms:** Prelude and `Data.List` folds and
  combinators, Rust `Iterator`, slice and `Option`/`Result` idioms;
  search by type.
- **Macro idioms:** `.xtlm` patterns from Rust `macro_rules!` and
  derive macros, PL/M `LITERALLY`, HLASM conditional assembly, Lisp and
  Scheme macros; the card shows call, expansion and result.
- **Find by example:** input and wanted output, candidates run in the
  browser.
