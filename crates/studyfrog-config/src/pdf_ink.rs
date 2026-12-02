//! `name.pdf.ink.toml`, next to the PDF it belongs to: the strokes the user wrote on its pages. The PDF
//! is never changed. Pages are 1-based in the file; points are in points from the top left of the page,
//! the same rule as the marks file, so a stroke stays in place when the zoom changes.

use std::collections::HashSet;

use serde::Deserialize;

use crate::error::{ConfigError, config_error, from_toml};
use crate::pdf_ink_pointer::{POINTER_KINDS, PointerKind, parse_pointer, pointer_name};

/// What is added to the PDF's file name to get its ink file.
pub const INK_SUFFIX: &str = ".ink.toml";
/// The only version of the file this build reads and writes.
pub const INK_VERSION: u32 = 1;
/// Most strokes one file may hold.
pub const MAX_STROKES: usize = 5000;
/// Most strokes one page may hold.
pub const MAX_STROKES_PER_PAGE: usize = 500;
/// Most points one stroke may hold.
pub const MAX_POINTS: usize = 2000;
/// Widest stroke, in points.
pub const MAX_WIDTH: f32 = 20.0;
/// The colours a stroke can have.
pub const INK_COLORS: [&str; 3] = ["black", "blue", "red"];
/// The colour and width of a new stroke.
pub const DEFAULT_INK_COLOR: &str = "black";
/// Width of a new stroke, in points.
pub const DEFAULT_INK_WIDTH: f32 = 1.5;

/// One point of a stroke: x and y in points from the top left, and the milliseconds since the stroke began
/// when they were recorded.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InkPoint {
    /// Distance from the left edge, in points.
    pub x: f32,
    /// Distance from the top edge, in points.
    pub y: f32,
    /// Milliseconds since the stroke began, when recorded.
    pub ms: Option<u32>,
}

/// One stroke drawn on one page.
#[derive(Debug, Clone, PartialEq)]
pub struct Stroke {
    /// Unique in the file.
    pub id: u32,
    /// Page, 0-based here.
    pub page: usize,
    /// A name from [`INK_COLORS`].
    pub color: String,
    /// Line width, in points.
    pub width: f32,
    /// The points in the order they were drawn.
    pub points: Vec<InkPoint>,
    /// What drew the stroke; `None` for a stroke written before this was recorded.
    pub pointer: Option<PointerKind>,
}

/// A whole ink file.
#[derive(Debug, Clone, PartialEq)]
pub struct InkFile {
    /// SHA-256 (hex) of the PDF the strokes were written on; empty when not known.
    pub pdf_sha256: String,
    /// Pages the PDF had when the strokes were written.
    pub pdf_pages: usize,
    /// All strokes.
    pub strokes: Vec<Stroke>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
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
struct RawStroke {
    id: u32,
    page: usize,
    color: String,
    width: f32,
    points: Vec<Vec<f32>>,
    #[serde(default)]
    pointer: Option<String>,
}

/// The ink file that belongs to a PDF path.
pub fn ink_path(pdf: &str) -> String {
    format!("{pdf}{INK_SUFFIX}")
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

fn render_point(p: &InkPoint) -> String {
    match p.ms {
        Some(t) => format!("[{}, {}, {t}]", p.x, p.y),
        None => format!("[{}, {}]", p.x, p.y),
    }
}

fn render_stroke(s: &Stroke) -> String {
    let points: Vec<String> = s.points.iter().map(render_point).collect();
    let pointer = s.pointer.map_or(String::new(), |k| {
        format!("pointer = \"{}\"\n", pointer_name(k))
    });
    format!(
        "\n[[stroke]]\nid = {}\npage = {}\ncolor = \"{}\"\nwidth = {}\npoints = [{}]\n{pointer}",
        s.id,
        s.page + 1,
        s.color,
        s.width,
        points.join(", ")
    )
}

/// The file text for an ink file, strokes in page order.
pub fn render_ink(file: &InkFile) -> String {
    let mut out = format!(
        "# Ink written on the PDF next to this file (edited in StudyFrog). The PDF itself is never changed.\n\
         version = {INK_VERSION}\npdf_sha256 = \"{}\"\npdf_pages = {}\n",
        file.pdf_sha256, file.pdf_pages
    );
    let mut sorted: Vec<&Stroke> = file.strokes.iter().collect();
    sorted.sort_by_key(|s| (s.page, s.id));
    sorted
        .into_iter()
        .for_each(|s| out.push_str(&render_stroke(s)));
    out
}
