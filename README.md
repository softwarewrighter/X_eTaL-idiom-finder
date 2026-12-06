# X_eTaL idiom finder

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
X_eTaL-libraries pinned, `just eval` and the gate. No catalog or site
yet. Next: the catalog's first entries (the idioms X_eTaL's own docs
already show), then the first page of the finder.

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
just gate            # the pre-commit gate: pins, warnings, spelling, markdown
just warnings        # no build or clippy warning in any Cargo workspace
```

To come with the catalog and the site, as in the sibling repositories
(the site is a Rust/Yew app on WebAssembly):

```bash
just test            # every catalog entry run and checked (reg-rs)
just pages           # build the site into pages/
just serve           # the finder at http://127.0.0.1:8493/ (this repository's port)
just publish         # publish pages/ as the gh-pages branch
```

Needs: Rust (cargo, the wasm32-unknown-unknown target),
[trunk](https://trunkrs.dev), Google Chrome (the browser check),
[just](https://github.com/casey/just),
[uv](https://github.com/astral-sh/uv), reg-rs and sw-markdown-checker.

## Documentation

- [`docs/scope.md`](docs/scope.md) -- what the finder is, its sources,
  the catalog, searching and running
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
