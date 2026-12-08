//! The page's model, run natively: every verified idiom, run by the
//! pinned xetal-play as the page runs it, prints the output and has
//! the type the catalog recorded (with `xetal eval` and `xetal type`).

use finder_site::{as_recorded, catalog, install, matches, run, type_of, Outcome};

#[test]
fn every_verified_idiom_runs_as_recorded() {
    install();
    let idioms = catalog().unwrap();
    assert!(idioms.len() >= 120);
    let mut bad = Vec::new();
    let mut ran = 0;
    for i in idioms.iter().filter(|i| i.verified()) {
        let src = i.program();
        let want = i.entry.output.clone().unwrap_or_default();
        match run(&src) {
            Outcome::Printed(got) if as_recorded(&got, &want) => {}
            o => bad.push(format!("{}: {:?}, recorded {:?}", i.id, o, want)),
        }
        let ty = type_of(&src);
        if ty != i.entry.ty {
            bad.push(format!("{}: type {:?}, recorded {:?}", i.id, ty, i.entry.ty));
        }
        ran += 1;
    }
    assert!(bad.is_empty(), "{} of {ran}:\n{}", bad.len(), bad.join("\n"));
}

#[test]
fn searching() {
    let idioms = catalog().unwrap();
    let hits = |q: &str| idioms.iter().filter(|i| matches(i, q)).map(|i| i.id.as_str()).collect::<Vec<_>>();
    assert_eq!(hits("").len(), idioms.len());
    assert!(hits("foldl").contains(&"left-fold"));
    assert!(hits("+/").contains(&"sum"));
    assert!(hits("LeetCode 485").contains(&"lc-485"));
    assert!(hits("no such idiom anywhere").is_empty());
}

#[test]
fn counterparts_in_language_order() {
    let idioms = catalog().unwrap();
    let iota = idioms.iter().find(|i| i.id == "iota").unwrap();
    assert_eq!(iota.counterparts.first().unwrap().0, "BQN");
    assert!(iota.counterparts.iter().any(|(l, c)| l == "GNU APL" && c == "\u{2373}N"));
}
