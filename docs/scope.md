# Scope: the X_eTaL idiom finder

A web tool to discover X_eTaL idioms and run them. This page says what
the finder is, what goes in its catalog, how an idiom is found and run,
and what it is not. The order of the work is in
[`plan.md`](plan.md).

## The question it answers

"I know how to say this in APL (or J, BQN, K, Haskell, Rust, Lisp,
HLASM): how is it said in X_eTaL?" and its converse, "what is this
X_eTaL phrase for?". The reader types a phrase they know, a name, a
type, or an input with the output they want, and gets X_eTaL idioms
that do it, each one runnable in the page, editable, with its
counterparts in the languages it came from.

## What an idiom is here

A short, named phrase that solves a problem that recurs, written the
way an experienced X_eTaL programmer would write it. Every idiom in
the catalog:

- runs: it has an example input and the expected output, and the
  pinned X_eTaL produces that output (checked by reg-rs, as every
  sibling repository checks its programs);
- has a type: the one the pinned `xetal` infers, pinned as a baseline;
- says where it comes from: the collection or language it was
  translated from, cited, never copied text;
- is honest about what does not carry over: an idiom with no X_eTaL
  counterpart is recorded as not applicable, with the reason, rather
  than forced (as `../compare-idioms` does).

There are two kinds.

### Expression idioms (`.xtl`)

Phrases of ordinary X_eTaL code: a sum is `'+ r_/ xs`, the differences
of neighbors `-2 '- n_wise xs`, the evens `(w_here 0 = xs m_od 2)
s_elect xs`.

### Macro idioms (`.xtlm`)

Patterns for macro libraries. An X_eTaL macro (`m:name<`, MC10) is a
function from the source text written beside its call to the source
that replaces it, run before the program is compiled; X_eTaL-libraries'
`Check`, `Csv`, `Dates` and others are written this way. Macro idioms
are the recurring shapes of such functions: a table of rows expanded
to one definition per row, a check named by its own source text, an
embedded notation checked at compile time, a value bound once so an
argument is evaluated once, a generated name that cannot capture the
caller's.

## Where the idioms come from

| Source | What it gives |
| ------ | ------------- |
| X_eTaL's own docs (`../X_eTaL/docs/idioms.md`, `rosetta.md`, `classics.md`, `learn-xetal.md`, `reference.md`) and `demos/rosetta/data.xtln` | the idioms X_eTaL already shows and checks: the first catalog entries |
| `../compare-idioms` | which classic idioms agree across APL, J, BQN, K, Uiua and X_eTaL on the same inputs, and which do not (with reasons) |
| APL: the FinnAPL idiom library, IBM's APL2 idioms | the oldest array idiom collection: grading, membership, run lengths, partitions |
| J: J Phrases, the J dictionary's examples | tacit forks and hooks, rank, `i.` and `e.` families |
| BQN: BQNcrate | modern array phrasings, under, structural idioms |
| K: Eugene McDonnell's K idioms, ngn/k examples | terse vector idioms, dictionaries as pairs of vectors |
| Haskell: the Prelude, `Data.List`, `Data.Map`, common folds and combinators | `foldr`/`scanl`, `zipWith`, `group`/`sortOn`, point-free composition, `iterate`/`until`, `Maybe`-style defaults |
| Rust: `Iterator` adapters, slices, `Option`/`Result` handling | `windows`, `chunks`, `fold`, `filter_map`, `take_while`, `?` and its X_eTaL counterpart (`t_ry<`) |
| Rust macros: `macro_rules!` and derive-style procedural macros | repetition (`$(...)*`), recursive expansion, internal rules, counting, small DSLs, generating one item per row |
| PL/M: `DECLARE name LITERALLY 'text'` | named text substitution: constants and abbreviations expanded before compiling |
| HLASM: conditional assembly (`AIF`, `AGO`, `SETA`/`SETB`/`SETC`), keyword and positional parameters, `&SYSNDX` | generation guided by tests at expansion time, defaulted keyword arguments, unique generated labels, macro libraries |
| Lisp and Scheme: `defmacro`, quasiquote, `gensym`, `syntax-rules` | templates with holes, hygiene, `when`/`unless`/`cond` built from simpler forms, `with-` wrappers, once-only evaluation, threading (`->`) |

The classic collections are cited and their idioms rewritten; their
texts are not copied. Where a source's idiom needs something X_eTaL
deliberately lacks (records, sum types, user keywords, mutation of
syntax trees rather than text), the entry says so: X_eTaL stays
scalars, arrays and tuples, and macros stay text to text.

## The catalog

One data file, `catalog/idioms.xtln` (the `.xtln` format X_eTaL
released for exactly this, D233), read by X_eTaL with `[]T_ABLE` and
`[]L_IST`, by scripts through `xetal data --json`, and by the site at
build time. Each entry:

| Field | Meaning |
| ----- | ------- |
| `id` | a stable slug: `sum`, `run-lengths`, `table-to-definitions` |
| `name` | a short English name |
| `kind` | `xtl` or `xtlm` |
| `category` | arithmetic, searching, sorting, grouping, text, structure, control, composition, macro-generation ... |
| `tags` | words to search by |
| `summary` | one sentence: what it does |
| `xetal` | the X_eTaL source |
| `input`, `output` | an example and the expected output, as the pinned `xetal` prints it |
| `type` | the inferred type (pinned by a baseline) |
| `uses` | X_eTaL-libraries imports it needs, if any |
| `counterparts` | the same idiom in APL, J, BQN, K, Uiua, Haskell, Rust, Python, Lisp/Scheme, PL/M, HLASM, as applies |
| `source` | where it comes from (collection, entry, or "X_eTaL docs/idioms.md") |
| `status` | `verified`, or `not-applicable` with `reason` |
| `see` | related idioms |

The exact layout is settled in the catalog step, against what `.xtln`
reads and writes.

## Finding an idiom

In the order they will be built:

1. **By words:** name, summary, tags, category (an index built when the
   site is built).
2. **By a phrase you know:** paste `+/`, `foldl (+) 0`,
   `iter().sum()` or `(reduce #'+ xs)` and find the idioms whose
   counterpart matches.
3. **By type:** as `xetal doc` searches by type: `[Num] -> Num` finds
   reductions.
4. **By example:** give an input and the output you want; the page
   runs the candidate idioms on that input in the browser and shows
   those that produce it (the finder's distinctive search, after the
   others work).

## Running an idiom

Each idiom's card shows its X_eTaL (plain ASCII and decorated, as the
X_eTaL playground draws it), runs it in the browser with the pinned
`xetal-play` compiled to WebAssembly, lets the reader edit the input or
the code and run again, and links to the X_eTaL playground with the
code filled in. A macro idiom shows its call, the source it expands
to, and the result of running that.

## The site

As in X_eTaL-algorithms and X_eTaL-data-structures: a Rust/Yew app on
WebAssembly under `site/`, built with trunk into `pages/` (not
tracked), published as the `gh-pages` branch (`just publish`), checked
in headless Chrome locally (`just browser-check`) and after publishing
(`just check-live`). This repository's local port is **8493**.

## Dependencies

X_eTaL and X_eTaL-libraries, each at a pinned, pushed commit
(`XETAL_COMMIT`, `LIBRARIES_COMMIT`), cloned into `work/` and never
edited. Nothing depends on this repository. What it needs from X_eTaL
(a missing built-in, a bug found while translating) goes in
`docs/xetal-asks.md`, never fixed from here; an idiom that turns out to
be a general function is proposed to X_eTaL-libraries.

## Not in scope

- A new interpreter, or changes to X_eTaL.
- Replacing X_eTaL's `docs/idioms.md`: that table stays the language's
  quick comparison; the finder is the searchable, runnable superset.
- Generating idioms with a model at run time: every entry is written,
  checked and pinned in the repository.
- Copying collections' text or code verbatim.

## Open questions

- Whether the counterparts in other languages are run (by
  `compare-idioms`' runtimes) or only cited; running them needs those
  runtimes, so the first catalog cites them and records which were
  checked there.
- Whether the "by example" search runs every idiom on the input or only
  those whose type fits it.
- Whether X_eTaL's `docs/idioms.md` should one day be generated from
  this catalog (an ask for X_eTaL, not a change made from here).
