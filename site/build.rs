//! The catalog compiled in, and the build's provenance for the footer.
//! The catalog is read by the pinned xetal's .xtln reader (`xetal data
//! --json`, bin/xetal, made by scripts/xetal.sh), as scripts/catalog.py
//! reads it, into OUT_DIR/catalog.json.

use std::process::Command;

fn run(cmd: &str, args: &[&str]) -> String {
    Command::new(cmd)
        .args(args)
        .output()
        .ok()
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| "unknown".into())
}

fn pin(file: &str) -> String {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    match text.trim() {
        "" => "unknown".into(),
        c => c.chars().take(7).collect(),
    }
}

fn main() {
    let out = std::env::var("OUT_DIR").expect("OUT_DIR");
    let json = Command::new("../bin/xetal")
        .args(["data", "--json", "../catalog/idioms.xtln"])
        .output()
        .expect("bin/xetal (scripts/xetal.sh makes it)");
    assert!(json.status.success(), "xetal data: {}", String::from_utf8_lossy(&json.stderr));
    std::fs::write(format!("{out}/catalog.json"), json.stdout).expect("write catalog.json");
    println!("cargo:rustc-env=BUILD_SHA={}", run("git", &["rev-parse", "--short", "HEAD"]));
    println!("cargo:rustc-env=BUILD_HOST={}", run("hostname", &["-s"]));
    println!("cargo:rustc-env=BUILD_TIMESTAMP={}", run("date", &["-u", "+%Y%m%dT%H%M%S"]));
    println!("cargo:rustc-env=XETAL_SHA={}", pin("../XETAL_COMMIT"));
    println!("cargo:rustc-env=LIBRARIES_SHA={}", pin("../LIBRARIES_COMMIT"));
    for f in ["../catalog/idioms.xtln", "../XETAL_COMMIT", "../LIBRARIES_COMMIT", "../.git/HEAD", "../.git/logs/HEAD"] {
        println!("cargo:rerun-if-changed={f}");
    }
}
