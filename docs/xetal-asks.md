# Asks for X_eTaL

Features the idiom finder needs that X_eTaL (or X_eTaL-libraries) does
not have yet, and bugs found while writing idioms with them. This
repository does not change X_eTaL: each ask is filed here (and taken
to `../X_eTaL`), the idiom uses the workaround noted below or is marked
not applicable until the ask lands, and the workaround is removed when
it lands in the known-good commit (`XETAL_COMMIT`, now 915a075;
X_eTaL-libraries at `LIBRARIES_COMMIT`, now 1f4cb9d).

Each entry: status (open, filed, landed, dropped), kind (feature, bug
or speed), which idioms need it, why, a minimal repro or example, and
the workaround in use.

## Policy: X_eTaL stays scalars, arrays and tuples

As in every sibling repository: this repository asks X_eTaL for
runtime and implementation improvements and bug fixes only, never for
new kinds of data or types, and macros stay text to text. An idiom
from another language that needs records, sum types, keywords or
syntax tree macros is recorded in the catalog as not applicable, with
the reason, not asked for here.

## Asks

| # | Status | Kind | Ask | Idioms | Workaround |
| - | ------ | ---- | --- | ------ | ---------- |
| 1 | open | feature | The playground opens a program given in its URL (for example `#src=` with the program encoded), so a page can link to it with code filled in | every idiom (a card's "open in the playground" link) | the finder's cards run and edit idioms themselves; its page links to the playground without a program |
