# The catalog

Every idiom the finder knows is in one data file,
[`catalog/idioms.xtln`](../catalog/idioms.xtln), in X_eTaL's `.xtln`
notation for data. This page says how the file is laid out, what each
field means, how the file is checked, and how to add an idiom.

## Reading it

- From X_eTaL: `"d:" d_ata< "idioms.xtln"` binds every entry with its
  exact type (`d:entry`, `d:counterparts`); `[]L_IST` and `[]T_ABLE`
  read the lists and tables as texts.
- From other languages: `just catalog` (`xetal data --json
  catalog/idioms.xtln`) prints the file as JSON, through the reader,
  which runs nothing.

## Layout

Six entries, as the Rosetta stone's data in X_eTaL is laid out:

| Entry | What it holds |
| ----- | ------------- |
| `idioms` | the idioms' keys (`sum`, `running-sum`), in alphabetical order of their names |
| `idiomNames` | the idioms' names, in the same order |
| `languages` | the keys of the languages counterparts are given in (`apl2`, `haskell`, `rust` ...) |
| `languageNames` | their names, in the same order (`GNU APL`, `Haskell`, `Rust` ...) |
| `entry` | each idiom's fields, by idiom then field |
| `counterparts` | how other languages write each idiom, by idiom then language |

A missing field or counterpart is simply absent: the reader gives the
empty text for it.

## Fields

| Field | Meaning |
| ----- | ------- |
| `name` | the idiom's name, as `idiomNames` gives it |
| `kind` | `xtl` (an expression idiom) or `xtlm` (a macro idiom) |
| `category` | arithmetic, arrays, binding, comparing, control, functions, io, modules, scans, searching, statistics, syntax, text |
| `tags` | words to search by, separated by spaces |
| `summary` | one sentence: what it does |
| `input` | the bindings the example runs with (`v := 1 2 3 4`), if any |
| `xetal` | the idiom in X_eTaL, ASCII, as typed |
| `output` | what the example prints, as the pinned `xetal eval --ascii` prints it |
| `type` | the example's type, as the pinned `xetal type` gives it |
| `source` | where the idiom and its counterparts come from |
| `status` | `verified`, `shown` or `not-applicable` |
| `reason` | why a `shown` idiom is not run, or why an idiom does not apply |

The three statuses:

- **verified:** the example runs: `input; xetal` prints `output`, and
  its type is `type`. Most idioms are verified.
- **shown:** written out but not run, because running it needs
  something a check cannot give (a file to read, standard input); the
  reason says what.
- **not-applicable:** X_eTaL has no counterpart, and the reason says
  why (records and sum types it deliberately lacks, for example); the
  entry stays, so a search finds the explanation.

## Checks

`just test` (also part of `just gate`):

1. The rules: names and keys line up and stay alphabetical, every
   field is known, every required field is there, a status's fields
   are present (a verified idiom has `xetal`, `output` and `type`), the
   X_eTaL is ASCII, counterparts name known idioms and languages.
2. Every verified idiom is run with the pinned X_eTaL, X_eTaL-libraries
   on its path, and its output and type compared with the file.
3. The file is in X_eTaL's canonical form: rewriting every entry with
   `[]X_PUT` changes nothing.
4. reg-rs: `catalog/tests/ID.rgt` pins each verified idiom's program,
   output and type (`scripts/catalog.py run ID`). `just bless` creates
   missing baselines and accepts changed ones; review the diff first.

## Adding an idiom

1. Add its key to `idioms` and its name to `idiomNames`, both in
   alphabetical order of the names.
2. Add its fields under `entry` and its counterparts under
   `counterparts`.
3. `just idiom ID` shows what it prints and its type: put them in
   `output` and `type`.
4. If the layout check fails, rewrite the file with X_eTaL's writer:
   `"idioms.xtln" []X_PUT ("entry", d:entry)` (and so for each entry)
   from a program beside a copy of the file that imports it with
   `"d:" d_ata< "idioms.xtln"`.
5. `just bless`, review the new baseline, `just test`.
