//! The text form of an occlusion block in the front matter: written by [`render_occlusion`], read by [`parse_occlusion`].

use crate::occlusion::{Mask, OCCLUSION_FIELD, Occlusion, OcclusionMode, UNIT};

/// A fraction in ten-thousandths as `0.0000` text.
fn fraction(v: u16) -> String {
    format!("{}.{:04}", v / UNIT, v % UNIT)
}

/// A fraction in `0` to `1` from text, in ten-thousandths; `None` when out of range.
fn parse_fraction(t: &str) -> Option<u16> {
    let v: f64 = t.parse().ok()?;
    (0.0..=1.0)
        .contains(&v)
        .then(|| (v * f64::from(UNIT)).round() as u16)
}

/// The text in double quotes, with backslashes and quotes escaped.
fn quote(t: &str) -> String {
    format!("\"{}\"", t.replace('\\', "\\\\").replace('"', "\\\""))
}

/// The text without its surrounding quotes, unescaped (unquoted text is kept as it is).
fn unquote(t: &str) -> String {
    let t = t.trim();
    let Some(inner) = t.strip_prefix('"').and_then(|r| r.strip_suffix('"')) else {
        return t.to_owned();
    };
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        out.push(if c == '\\' {
            chars.next().unwrap_or('\\')
        } else {
            c
        });
    }
    out
}

/// The front-matter name of a mode.
fn mode_name(m: OcclusionMode) -> &'static str {
    match m {
        OcclusionMode::HideAll => "hide_all",
        OcclusionMode::HideOne => "hide_one",
    }
}

/// The block as written in the front matter (ending in a newline).
pub fn render_occlusion(o: &Occlusion) -> String {
    let mut out = format!(
        "{OCCLUSION_FIELD}:\n  image: {}\n  mode: {}\n  masks:\n",
        quote(&o.image),
        mode_name(o.mode)
    );
    for m in &o.masks {
        let line = format!(
            "{} {} {} {} {}",
            fraction(m.x),
            fraction(m.y),
            fraction(m.w),
            fraction(m.h),
            m.label
        );
        out.push_str(&format!("    - {}\n", quote(line.trim_end())));
    }
    out
}

/// One mask line: four fractions and a label; `None` when it does not fit the picture.
fn parse_mask(item: &str) -> Option<Mask> {
    let text = unquote(item);
    let mut parts = text.splitn(5, ' ');
    let mut next = || parse_fraction(parts.next()?);
    let (x, y, w, h) = (next()?, next()?, next()?, next()?);
    let label = parts.next().unwrap_or("").trim().to_owned();
    let fits = w > 0
        && h > 0
        && u32::from(x) + u32::from(w) <= u32::from(UNIT)
        && u32::from(y) + u32::from(h) <= u32::from(UNIT);
    fits.then_some(Mask { x, y, w, h, label })
}

/// The block read back from its front-matter text; `None` when it is not a well-formed block.
pub fn parse_occlusion(text: &str) -> Option<Occlusion> {
    let mut o = Occlusion::default();
    for line in text.lines().skip(1) {
        let t = line.trim();
        if let Some(v) = t.strip_prefix("image:") {
            o.image = unquote(v);
        } else if let Some(v) = t.strip_prefix("mode:") {
            o.mode = match v.trim() {
                "hide_one" => OcclusionMode::HideOne,
                "hide_all" => OcclusionMode::HideAll,
                _ => return None,
            };
        } else if let Some(v) = t.strip_prefix("- ") {
            o.masks.push(parse_mask(v)?);
        } else if !(t.is_empty() || t == "masks:") {
            return None;
        }
    }
    (!o.image.is_empty()).then_some(o)
}
