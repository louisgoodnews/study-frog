//! Image occlusion (STORY-0109, `docs/specs/image-occlusion.md`): rectangles hiding parts of a picture, kept
//! in the card's front matter as an `occlusion` block of plain text. The picture file is never changed.
//! Coordinates are fractions of the picture's width and height in ten-thousandths. Pure.
//!
//! ```yaml
//! occlusion:
//!   image: "assets/brain.png"
//!   mode: hide_all
//!   masks:
//!     - "0.1200 0.3400 0.2000 0.0500 Hippocampus"
//! ```

use crate::doc::{Doc, RawEntry};
pub use crate::occlusion_text::{parse_occlusion, render_occlusion};

/// The front-matter key.
pub const OCCLUSION_FIELD: &str = "occlusion";
/// One whole width or height.
pub const UNIT: u16 = 10_000;

/// One hidden rectangle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mask {
    /// Left edge, in ten-thousandths of the width.
    pub x: u16,
    /// Top edge, in ten-thousandths of the height.
    pub y: u16,
    /// Width.
    pub w: u16,
    /// Height.
    pub h: u16,
    /// What it hides (compared with a typed answer); may be empty.
    pub label: String,
}

/// How a run shows the masks.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum OcclusionMode {
    /// Every mask hides its part; the one asked is marked.
    #[default]
    HideAll,
    /// Only the mask asked hides its part.
    HideOne,
}

/// The masks of a card over one picture.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Occlusion {
    /// The picture, relative to the vault.
    pub image: String,
    /// Hide all or hide one.
    pub mode: OcclusionMode,
    /// The rectangles, in order (the order the run asks them).
    pub masks: Vec<Mask>,
}

/// A mask from fractions (clamped into the picture), with its label.
pub fn mask_from_unit((x, y, w, h): (f32, f32, f32, f32), label: &str) -> Mask {
    let q = |v: f32| (v.clamp(0.0, 1.0) * f32::from(UNIT)).round() as u16;
    let (x, y) = (q(x).min(UNIT - 1), q(y).min(UNIT - 1));
    Mask {
        x,
        y,
        w: q(w).clamp(1, UNIT - x),
        h: q(h).clamp(1, UNIT - y),
        label: label.trim().to_owned(),
    }
}

/// The mask as fractions `(x, y, w, h)`.
pub fn unit_of(m: &Mask) -> (f32, f32, f32, f32) {
    let f = |v: u16| f32::from(v) / f32::from(UNIT);
    (f(m.x), f(m.y), f(m.w), f(m.h))
}

/// The extra entries of a card (none for other documents).
fn entries(doc: &Doc) -> Option<&Vec<RawEntry>> {
    match doc {
        Doc::Card(c) => Some(&c.extra),
        _ => None,
    }
}

/// The occlusion of a card, if it has a well-formed block.
pub fn occlusion_of(doc: &Doc) -> Option<Occlusion> {
    let entry = entries(doc)?.iter().find(|e| e.key == OCCLUSION_FIELD)?;
    parse_occlusion(&entry.text)
}

/// The card with its occlusion block replaced (or removed for `None`); other documents unchanged.
pub fn with_occlusion(doc: &Doc, o: Option<&Occlusion>) -> Doc {
    let mut out = doc.clone();
    if let Doc::Card(c) = &mut out {
        c.extra.retain(|e| e.key != OCCLUSION_FIELD);
        if let Some(o) = o {
            c.extra.push(RawEntry {
                key: OCCLUSION_FIELD.to_owned(),
                text: render_occlusion(o),
            });
        }
    }
    out
}

/// The picture paths `![..](path)` of a text, in order.
pub fn images_in(text: &str) -> Vec<String> {
    text.match_indices("![")
        .filter_map(|(i, _)| {
            let rest = &text[i..];
            let open = rest.find("](")?;
            let close = rest[open..].find(')')?;
            Some(rest[open + 2..open + close].trim().to_owned())
        })
        .collect()
}

/// The text without its pictures (what a run shows next to the masked picture).
pub fn without_images(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(i) = rest.find("![") {
        let Some(end) = rest[i..]
            .find("](")
            .and_then(|o| rest[i + o..].find(')').map(|c| i + o + c + 1))
        else {
            break;
        };
        out.push_str(&rest[..i]);
        rest = &rest[end..];
    }
    out.push_str(rest);
    out.trim().to_owned()
}
