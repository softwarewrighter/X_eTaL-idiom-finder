### Saga 1: foundations (`idiom-finder-foundations`)

From an empty repository to a published finder over the idioms X_eTaL
already documents, every one run by the pinned X_eTaL.

1. **bootstrap.** The process and the scope: `CLAUDE.md` (the
   agentrail briefing, applied, and this repository's rules),
   `AGENTS.md` a link to it, `COPYRIGHT` and `LICENSE` as in the
   sibling repositories, the README (intro, overview, status, build,
   copyright, license), `docs/scope.md`, this plan, `CHANGES.md`,
   `.gitignore`.
2. **tooling.** Pins and tasks as in X_eTaL-algorithms: `XETAL_COMMIT`
   and `LIBRARIES_COMMIT` (the newest pushed commits), `scripts/xetal.sh`
   and `scripts/libraries.sh` cloning into `work/`, the `justfile`
   (`xetal`, `libraries`, `versions`, `eval`, `gate`, `warnings`,
   `spelling`, `status`), `rust-toolchain.toml`, the gate (spelling,
   markdown, warnings), `docs/xetal-asks.md`.
3. **catalog.** `catalog/idioms.xtln`, its layout settled against what
   `.xtln` reads and writes; the first entries imported from X_eTaL's
   `docs/idioms.md` and `demos/rosetta/data.xtln` (with their
   counterparts), each run by the pinned `xetal` and checked by reg-rs
   (output and type baselines); `just test`, `just bless`.
4. **site.** The finder's first page: `site/`, Rust/Yew on WebAssembly
   with the pinned `xetal-play`; the catalog compiled in, search by
   words, a card per idiom running its X_eTaL in the browser, editable;
   `just pages`, `just serve` (port 8493), `just browser-check`, in the
   gate.
5. **publish.** `just publish` (the `gh-pages` branch) and
   `just check-live`; the README's live link; GitHub Pages enabled.
6. **release.** README status, plan review, Saga 2's steps, archive.

