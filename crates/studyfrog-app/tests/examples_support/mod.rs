#![allow(dead_code, unused_imports, clippy::unwrap_used, clippy::expect_used)] // shared example helpers
//! Helpers for the example-script tests: the example folder, a home that opens a scratch vault, and
//! running `studyfrog script` against it.

use crate::bin_common::*;

pub fn examples() -> PathBuf {
    PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR")
            .unwrap_or_else(|_| env!("CARGO_MANIFEST_DIR").to_owned()),
    )
    .join("../../examples/scripts")
}

pub fn example(name: &str) -> String {
    examples()
        .join(name)
        .canonicalize()
        .unwrap()
        .display()
        .to_string()
}

/// A home whose last vault is `v`, so a headless instance opens it.
pub fn home_for(label: &str, v: &Path) -> PathBuf {
    let home = dir(label);
    std::fs::create_dir_all(home.join("config")).unwrap();
    std::fs::write(
        home.join("config/app.toml"),
        format!("vault = {:?}\n", v.display().to_string()),
    )
    .unwrap();
    home
}

pub fn script(home: &Path, args: &[&str]) -> (Option<i32>, String, String) {
    let o = Command::new(BIN)
        .arg("script")
        .args(args)
        .env("STUDYFROG_HOME", home)
        .output()
        .unwrap();
    let text = |b: Vec<u8>| String::from_utf8(b).unwrap();
    (o.status.code(), text(o.stdout), text(o.stderr))
}

pub fn has_python() -> bool {
    Command::new("python3")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

pub fn setup(label: &str) -> Option<(PathBuf, PathBuf)> {
    if !has_python() {
        eprintln!("SKIPPED: python3 is not installed");
        return None;
    }
    let v = dir(&format!("{label}-vault"));
    vault(&v);
    Some((home_for(&format!("{label}-home"), &v), v))
}
