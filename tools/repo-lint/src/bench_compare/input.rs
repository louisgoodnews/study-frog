//! Reads run files: one median per line, with `#` comments and blank lines skipped.

use std::path::Path;

use super::compare::{Comparison, compare};

/// Parses one median per line; rejects anything that is not a positive, finite time.
pub fn parse_samples(text: &str) -> Result<Vec<f64>, String> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(parse_one)
        .collect()
}

/// Parses a single trimmed line as a positive, finite time in ns.
fn parse_one(line: &str) -> Result<f64, String> {
    let v: f64 = line
        .parse()
        .map_err(|_| format!("not a number: `{line}`"))?;
    if v.is_finite() && v > 0.0 {
        Ok(v)
    } else {
        Err(format!("not a positive time: `{line}`"))
    }
}

/// Reads two run files and compares them.
pub fn run(base: &Path, new: &Path) -> Result<Comparison, String> {
    let read = |p: &Path| -> Result<Vec<f64>, String> {
        let text = std::fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
        parse_samples(&text).map_err(|e| format!("{}: {e}", p.display()))
    };
    compare(&read(base)?, &read(new)?)
}
