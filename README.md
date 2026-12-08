# X_eTaL idiom finder

<p align="center">
  <b><a href="https://softwarewrighter.github.io/X_eTaL-idiom-finder/">The idiom finder, live</a></b>
  -- search every idiom by name, tag, or a phrase you know from APL, J,
  BQN, K, Haskell or Rust
</p>

<p align="center">
  <a href="https://softwarewrighter.github.io/X_eTaL-idiom-finder/"><img src="images/finder.png" alt="The X_eTaL idiom finder: a search box above cards, each idiom's X_eTaL, its output and its counterparts" width="800"></a>
</p>

A web tool to discover idioms in
[X_eTaL](https://github.com/softwarewrighter/X_eTaL), the eXperimental
Extensible Typed Array Language, and run them: type a phrase you know
from APL, J, BQN, K, Haskell, Rust or Lisp, a name, or a type, and get
the X_eTaL idiom that does it, running in your browser.

## Overview

X_eTaL asks what an APL-family array language would look like if it
were designed today: whole-array programming as in APL, J and BQN,
inferred static types and typed composition from Haskell, checked
interfaces in the spirit of Rust, and plain ASCII source (`'+ r_/ xs`)
drawn as readable typography. Most of what makes such a language
usable is knowing its idioms: the short phrases that say a common thing
the way an experienced programmer would.

The finder is a catalog of those idioms and a page to search and run
them:

- **Expression idioms** (`.xtl`): sums, scans, grades, membership, run
  lengths, partitions, folds, compositions, each with its counterparts
  in the array languages (APL, J, BQN, K, Uiua) and in Haskell, Rust and
  others.
- **Macro idioms** (`.xtlm`): patterns for X_eTaL's text-to-text macros,
  drawn from Rust `macro_rules!`, PL/M, HLASM conditional assembly and
  Lisp and Scheme macros.
- **Every idiom runs:** each has an example input and its expected
  output, checked against a pinned X_eTaL; the page runs it in the
  browser (WebAssembly) and lets you edit and run it again.
- **Honest gaps:** an idiom with no X_eTaL counterpart is listed as not
  applicable, with the reason.

[`docs/scope.md`](docs/scope.md) has the details: what an idiom is
here, the sources, the catalog's fields and the ways to search.

**The ecosystem**, one question per repository:

| Repository | What it holds |
| ---------- | ------------- |
| [X_eTaL](https://github.com/softwarewrighter/X_eTaL) | the language: interpreter, REPL, editor, notebook, [browser playground](https://softwarewrighter.github.io/X_eTaL/) |
| [X_eTaL-libraries](https://github.com/softwarewrighter/X_eTaL-libraries) | reusable `.xtl` libraries and `.xtlm` macro libraries |
| [X_eTaL-algorithms](https://github.com/softwarewrighter/X_eTaL-algorithms) | algorithms: several implementations each, their laws, their traces |
| [X_eTaL-data-structures](https://github.com/softwarewrighter/X_eTaL-data-structures) | reusable data structures |
| [X_eTaL-idiom-finder](https://github.com/softwarewrighter/X_eTaL-idiom-finder) (here) | idioms: find them, see their counterparts, run them |

## Status

Starting. The repository has its process (agentrail, `CLAUDE.md`), its
scope ([`docs/scope.md`](docs/scope.md)) and its plan
([`docs/plan.md`](docs/plan.md)), and its tasks: X_eTaL and
X_eTaL-libraries pinned, `just eval` and the gate; and its catalog,
[`catalog/idioms.xtln`](catalog/idioms.xtln): 120 idioms, the ones
X_eTaL's own docs show (its idioms table and Rosetta stone), the
statistics beside the mean (maximum, minimum, median, mode), 27
everyday Haskell idioms that X_eTaL says easily (take, drop, folds,
any and all, nub, takeWhile, sortOn, lookup with a default, words ...)
and 22 classic APL, J, BQN and K idioms (the unique mask, frequencies,
ranks as the grade of the grade, primes by a divisor table, digits in a
base, run lengths, removing leading blanks, the matrix product ...),
whose APL, J, BQN, K and Uiua forms were each run in those languages'
own interpreters, and 18 LeetCode and Advent of Code problems as
array-language videos solve them (Max Consecutive Ones, Richest
Customer Wealth, the calorie groups of 2022 day 1 ...), their array
forms run the same way. Every idiom has its counterparts in up to eleven
languages (APL, BQN, J, K, Uiua, Haskell, Rust, Python, JavaScript,
Java, C++). 116 run with the pinned
X_eTaL, their outputs and types checked; 3 are shown but not run
(reading a file, reading a line, writing a file); 1 is not applicable
(pattern matching), with the reason. The finder is
[live](https://softwarewrighter.github.io/X_eTaL-idiom-finder/): search
the catalog (a search can be shared: `?q=leetcode`); every verified
idiom runs in your browser by the pinned X_eTaL compiled to
WebAssembly, its output checked against the one recorded at the
command line; edit any idiom and run it again (Ctrl or Cmd + Enter).

## Build

X_eTaL and X_eTaL-libraries are used at known-good commits
(`XETAL_COMMIT`, `LIBRARIES_COMMIT`): `just xetal` clones X_eTaL into
`work/xetal` and builds `bin/xetal`, `just libraries` clones
X_eTaL-libraries into `work/libraries`. No copy is tracked.

```bash
just                 # list the tasks
just xetal           # get and build xetal at XETAL_COMMIT
just libraries       # get X_eTaL-libraries at LIBRARIES_COMMIT
just versions        # the pins and the binary's version
just eval "'+ r_/ 3 1 4 1 5"
just test            # the catalog: every idiom run, outputs and types checked (reg-rs)
just idiom sum       # one idiom: its program, output and type
just catalog         # the catalog as JSON
just bless           # create or accept baselines (review the diff!)
just gate            # the pre-commit gate: pins, catalog, warnings, spelling, markdown
just warnings        # no build or clippy warning in any Cargo workspace
```

The site:

```bash
just pages           # build the site into pages/ (committed; a push to main deploys it)
just serve           # the finder at http://127.0.0.1:8493/, rebuilt on change (this repository's port)
just test-site       # the site's model: every verified idiom run by xetal-play as recorded
just browser-check   # pages/ in headless Chrome: every verified idiom runs as recorded
just check-live      # the same checks on the published finder
just screenshot      # images/finder.png from the live page
```

The site is `site/`, a Rust/Yew app on WebAssembly with the pinned
X_eTaL's `xetal-play` and the catalog compiled in, built by trunk.
`pages/` is built locally and committed; a push to `main` that changes
it runs `.github/workflows/pages.yml`, which deploys it to GitHub Pages
(nothing is built on GitHub). The gate checks that `pages/` is current
(`pages/INPUTS`, a fingerprint of what it is built from) and runs the
site's checks.

Needs: Rust (cargo, the wasm32-unknown-unknown target),
[trunk](https://trunkrs.dev), Google Chrome (the browser check),
[just](https://github.com/casey/just),
[uv](https://github.com/astral-sh/uv), reg-rs and sw-markdown-checker.

## Documentation

- [`docs/scope.md`](docs/scope.md) -- what the finder is, its sources,
  the catalog, searching and running
- [`docs/catalog.md`](docs/catalog.md) -- the catalog's layout and
  fields, its checks, adding an idiom
- [`docs/plan.md`](docs/plan.md) -- the sagas and their steps
- [`docs/xetal-asks.md`](docs/xetal-asks.md) -- what this repository
  needs from X_eTaL
- [`docs/toolchain.md`](docs/toolchain.md) -- the pinned Rust and the
  warning checks
- [`CHANGES.md`](CHANGES.md) -- every commit, newest first
- [`CLAUDE.md`](CLAUDE.md) (also `AGENTS.md`) -- the agent workflow
  (agentrail sagas) and rules

## Development

Development is tracked with agentrail sagas, as in X_eTaL: `agentrail
status` shows the current step, `agentrail next` its instructions.
Every step ends with the gate passing, docs updated, a commit to `main`
and a push.

## Related Projects

- [X_eTaL](https://github.com/softwarewrighter/X_eTaL) -- the language
  ([try it live](https://softwarewrighter.github.io/X_eTaL/)); its
  `docs/idioms.md` compares everyday idioms across languages
- [compare-idioms](https://github.com/softwarewrighter/compare-idioms)
  -- the same idiom run in each array language and checked for the same
  output
- [X_eTaL-libraries](https://github.com/softwarewrighter/X_eTaL-libraries)
  -- libraries and macro libraries the idioms may use
- [X_eTaL-algorithms](https://github.com/softwarewrighter/X_eTaL-algorithms)
  -- classic algorithms in X_eTaL ([live](https://softwarewrighter.github.io/X_eTaL-algorithms/))

## Links

- Blog: [Software Wrighter Lab](https://software-wrighter-lab.github.io/)
- Discord: [Join the community](https://discord.com/invite/Ctzk5uHggZ)
- YouTube: [Software Wrighter](https://www.youtube.com/@SoftwareWrighter)

## Copyright

Copyright (c) 2026 Michael A Wright

## License

MIT. See [`LICENSE`](LICENSE) and [`COPYRIGHT`](COPYRIGHT).
