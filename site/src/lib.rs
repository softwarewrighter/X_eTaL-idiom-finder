//! The finder's model: the catalog (catalog/idioms.xtln, compiled in),
//! searching it, and running an idiom's program with the pinned
//! xetal-play, as `xetal eval` runs it at the command line.

use serde::Deserialize;
use std::collections::BTreeMap;

/// The catalog as the .xtln reader gives it (`xetal data --json`).
pub const CATALOG_JSON: &str = include_str!(concat!(env!("OUT_DIR"), "/catalog.json"));

/// One idiom's fields (docs/catalog.md).
#[derive(Debug, Clone, Default, Deserialize, PartialEq)]
pub struct Entry {
    pub name: String,
    pub kind: String,
    pub category: String,
    pub tags: String,
    pub summary: String,
    #[serde(default)]
    pub input: Option<String>,
    #[serde(default)]
    pub xetal: Option<String>,
    #[serde(default)]
    pub output: Option<String>,
    #[serde(default, rename = "type")]
    pub ty: Option<String>,
    pub source: String,
    pub status: String,
    #[serde(default)]
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Raw {
    idioms: Vec<String>,
    languages: Vec<String>,
    language_names: Vec<String>,
    entry: BTreeMap<String, Entry>,
    #[serde(default)]
    counterparts: BTreeMap<String, BTreeMap<String, String>>,
}

/// An idiom: its key, its fields, its counterparts (language name,
/// code) in the catalog's language order, and the lowercased text a
/// search looks in.
#[derive(Debug, Clone, PartialEq)]
pub struct Idiom {
    pub id: String,
    pub entry: Entry,
    pub counterparts: Vec<(String, String)>,
    hay: String,
}

impl Idiom {
    /// The program as it runs: the example input, then the idiom.
    pub fn program(&self) -> String {
        let src = self.entry.xetal.clone().unwrap_or_default();
        match self.entry.input.as_deref() {
            Some(i) if !i.is_empty() => format!("{i}\n{src}"),
            _ => src,
        }
    }

    pub fn verified(&self) -> bool {
        self.entry.status == "verified"
    }
}

/// The catalog's idioms, in its order (alphabetical by name).
pub fn catalog() -> Result<Vec<Idiom>, String> {
    let raw: Raw = serde_json::from_str(CATALOG_JSON).map_err(|e| format!("catalog: {e}"))?;
    let names: BTreeMap<_, _> = raw.languages.iter().zip(&raw.language_names).collect();
    raw.idioms
        .iter()
        .map(|id| {
            let entry = raw.entry.get(id).cloned().ok_or(format!("catalog: no entry for {id}"))?;
            let cp = raw.counterparts.get(id);
            let counterparts: Vec<(String, String)> = raw
                .languages
                .iter()
                .filter_map(|l| cp.and_then(|c| c.get(l)).map(|code| (names[l].to_string(), code.clone())))
                .collect();
            let mut hay = vec![id.as_str(), &entry.name, &entry.tags, &entry.summary, &entry.category];
            hay.extend(entry.xetal.as_deref());
            hay.extend(counterparts.iter().map(|(_, c)| c.as_str()));
            let hay = hay.join(" ").to_lowercase();
            Ok(Idiom { id: id.clone(), entry, counterparts, hay })
        })
        .collect()
}

/// Whether an idiom matches a query: every word of it, lowercased, is
/// in the idiom's name, tags, summary, category, key, X_eTaL or a
/// counterpart (so `foldl`, `+/` and `iter().map` find idioms too).
pub fn matches(idiom: &Idiom, query: &str) -> bool {
    let q = query.to_lowercase();
    q.split_whitespace().all(|w| idiom.hay.contains(w))
}

/// What a run printed, or X_eTaL's error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Printed(String),
    Failed(String),
}

/// Install an in-memory store (a browser has no file system), once,
/// before the first run; X_eTaL's own libraries (Combinators ...) are
/// built in.
pub fn install() {
    xetal_store::install(std::sync::Arc::new(xetal_store::Memory::default()));
}

/// Run `src` (seed 1, as the catalog's outputs were recorded) with the
/// pinned X_eTaL.
pub fn run(src: &str) -> Outcome {
    let r = xetal_play::run(src, 1);
    match r.err.trim().is_empty() {
        true => Outcome::Printed(r.out.trim_end_matches('\n').to_string()),
        false => Outcome::Failed(r.err.trim_end().to_string()),
    }
}

/// Whether a run printed the output the catalog recorded (recorded
/// with `--ascii`: a box drawn in the browser is compared in ASCII).
pub fn as_recorded(printed: &str, recorded: &str) -> bool {
    let ascii: Vec<String> = printed.lines().map(xetal_grid::to_ascii).collect();
    ascii.join("\n") == recorded
}

/// The type of the program's last item, as `xetal type` gives it.
pub fn type_of(src: &str) -> Option<String> {
    xetal_play::check(src).last().map(|t| t.trim().to_string())
}

/// The program drawn decorated: (text, CSS class) runs, as X_eTaL draws it.
pub fn decorated(src: &str) -> Vec<(String, String)> {
    xetal_play::decorated(src)
        .into_iter()
        .map(|s| (s.text, format!("x-{:?}", s.class).to_lowercase()))
        .collect()
}
