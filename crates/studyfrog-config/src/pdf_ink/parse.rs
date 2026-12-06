//! Reading the ink file: the TOML shape, the checks on each stroke, and the checks on the whole file.

use std::collections::HashSet;

use serde::Deserialize;

use super::{
    INK_COLORS, INK_VERSION, InkFile, InkPoint, MAX_POINTS, MAX_STROKES, MAX_STROKES_PER_PAGE,
    MAX_WIDTH, Stroke,
};
use crate::error::{ConfigError, config_error, from_toml};
use crate::pdf_ink_pointer::{POINTER_KINDS, parse_pointer};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
/// The ink file as TOML reads it.
struct RawFile {
    version: Option<u32>,
    #[serde(default)]
    pdf_sha256: String,
    #[serde(default)]
    pdf_pages: usize,
    #[serde(default)]
    stroke: Vec<RawStroke>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
/// One stroke as TOML reads it.
struct RawStroke {
    id: u32,
    page: usize,
    color: String,
    width: f32,
    points: Vec<Vec<f32>>,
    #[serde(default)]
    pointer: Option<String>,
}

/// A point from `[x, y]` or `[x, y, milliseconds]`; `None` when the values are not of that shape.
fn point(raw: &[f32]) -> Option<InkPoint> {
    let finite = raw.iter().all(|v| v.is_finite());
    match raw {
        [x, y] if finite => Some(InkPoint {
            x: *x,
            y: *y,
            ms: None,
        }),
        [x, y, t] if finite && *t >= 0.0 && t.fract() == 0.0 && *t <= u32::MAX as f32 => {
            Some(InkPoint {
                x: *x,
                y: *y,
                ms: Some(*t as u32),
            })
        }
        _ => None,
    }
}

/// Check one raw stroke and turn it into a stroke, with its page counted from 0.
fn convert(raw: RawStroke) -> Result<Stroke, ConfigError> {
    let id = raw.id;
    let bad = |what: &str| config_error(None, format!("stroke {id}: {what}"));
    if raw.page == 0 {
        return Err(bad("pages start at 1"));
    }
    if !INK_COLORS.contains(&raw.color.as_str()) {
        return Err(bad(&format!("unknown colour \"{}\"", raw.color)));
    }
    if !(raw.width.is_finite() && raw.width > 0.0 && raw.width <= MAX_WIDTH) {
        return Err(bad("the width must be more than 0 and at most 20 points"));
    }
    if raw.points.is_empty() || raw.points.len() > MAX_POINTS {
        return Err(bad("a stroke needs between 1 and 2000 points"));
    }
    let points = raw
        .points
        .iter()
        .map(|p| point(p))
        .collect::<Option<Vec<_>>>()
        .ok_or_else(|| bad("a point needs x and y, and optionally a time in whole milliseconds"))?;
    let pointer = match raw.pointer {
        None => None,
        Some(name) => Some(parse_pointer(&name).ok_or_else(|| {
            bad(&format!(
                "unknown pointer \"{name}\", one of {POINTER_KINDS:?}"
            ))
        })?),
    };
    Ok(Stroke {
        id,
        page: raw.page - 1,
        color: raw.color,
        width: raw.width,
        points,
        pointer,
    })
}

/// Most strokes one page holds in `strokes`, checked against [`MAX_STROKES_PER_PAGE`].
fn page_over_limit(strokes: &[Stroke]) -> Option<usize> {
    let mut per_page = std::collections::HashMap::new();
    for s in strokes {
        *per_page.entry(s.page).or_insert(0usize) += 1;
    }
    per_page
        .into_iter()
        .find(|(_, n)| *n > MAX_STROKES_PER_PAGE)
        .map(|(page, _)| page + 1)
}

/// Parse an ink file. Unknown keys, another version, repeated ids, bad colours, widths or points,
/// and too many strokes (in all or on one page) are errors.
pub fn parse_ink(text: &str) -> Result<InkFile, ConfigError> {
    let raw: RawFile = toml::from_str(text).map_err(|e| from_toml(text, &e))?;
    if raw.version != Some(INK_VERSION) {
        return Err(config_error(
            None,
            format!("the ink file must have version = {INK_VERSION}"),
        ));
    }
    if raw.stroke.len() > MAX_STROKES {
        return Err(config_error(
            None,
            format!("more than {MAX_STROKES} strokes in one file"),
        ));
    }
    let strokes = raw
        .stroke
        .into_iter()
        .map(convert)
        .collect::<Result<Vec<_>, _>>()?;
    let mut seen = HashSet::new();
    if let Some(s) = strokes.iter().find(|s| !seen.insert(s.id)) {
        return Err(config_error(None, format!("the id {} is used twice", s.id)));
    }
    if let Some(page) = page_over_limit(&strokes) {
        return Err(config_error(
            None,
            format!("page {page} has more than {MAX_STROKES_PER_PAGE} strokes"),
        ));
    }
    Ok(InkFile {
        pdf_sha256: raw.pdf_sha256,
        pdf_pages: raw.pdf_pages,
        strokes,
    })
}
