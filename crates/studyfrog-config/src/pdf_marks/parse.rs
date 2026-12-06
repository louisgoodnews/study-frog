//! Reading the notes file: the TOML shape, the checks on each mark, and the checks on the whole file.

use std::collections::HashSet;

use serde::Deserialize;

use super::{MARK_COLORS, MAX_MARKS, MarkKind, MarkRect, PdfMark};
use crate::error::{ConfigError, config_error, from_toml};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
/// The file as TOML reads it.
struct RawFile {
    #[serde(default)]
    mark: Vec<RawMark>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
/// One mark as TOML reads it.
struct RawMark {
    id: u32,
    page: usize,
    kind: String,
    color: String,
    rects: Vec<[f32; 4]>,
    #[serde(default)]
    text: String,
    #[serde(default)]
    note: String,
}

/// Check one raw mark and turn it into a mark, with its page counted from 0.
fn convert(raw: RawMark) -> Result<PdfMark, ConfigError> {
    let kind = match raw.kind.as_str() {
        "highlight" => MarkKind::Highlight,
        "note" => MarkKind::Note,
        other => {
            return Err(config_error(
                None,
                format!("mark {}: unknown kind \"{other}\"", raw.id),
            ));
        }
    };
    if raw.page == 0 {
        return Err(config_error(
            None,
            format!("mark {}: pages start at 1", raw.id),
        ));
    }
    if !MARK_COLORS.iter().any(|(n, _)| *n == raw.color) {
        return Err(config_error(
            None,
            format!("mark {}: unknown colour \"{}\"", raw.id, raw.color),
        ));
    }
    if raw.rects.is_empty() || raw.rects.iter().flatten().any(|v| !v.is_finite()) {
        return Err(config_error(
            None,
            format!(
                "mark {}: it needs at least one rectangle of numbers",
                raw.id
            ),
        ));
    }
    let rects = raw
        .rects
        .iter()
        .map(|r| MarkRect {
            x: r[0],
            y: r[1],
            width: r[2],
            height: r[3],
        })
        .collect();
    Ok(PdfMark {
        id: raw.id,
        page: raw.page - 1,
        kind,
        color: raw.color,
        rects,
        covered: raw.text,
        note: raw.note,
    })
}

/// Parse a notes file. Unknown keys, repeated ids, bad colours and too many marks are errors.
pub fn parse_marks(text: &str) -> Result<Vec<PdfMark>, ConfigError> {
    let raw: RawFile = toml::from_str(text).map_err(|e| from_toml(text, &e))?;
    if raw.mark.len() > MAX_MARKS {
        return Err(config_error(None, format!("more than {MAX_MARKS} marks")));
    }
    let marks = raw
        .mark
        .into_iter()
        .map(convert)
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = HashSet::new();
    match marks.iter().find(|m| !seen.insert(m.id)) {
        Some(m) => Err(config_error(None, format!("the id {} is used twice", m.id))),
        None => Ok(marks),
    }
}
