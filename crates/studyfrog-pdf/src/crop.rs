//! Rectangular crop selection and coordinate schema for PDF visual excerpts.
//!
//! Stores bounding box coordinates in URL anchor / frontmatter format:
//! `path/to/doc.pdf#page=N&bbox=x,y,w,h`

pub use crate::crop_geometry::{
    compute_crop_rect, crop_rect_area, is_valid_crop_anchor, is_valid_crop_rect,
    normalized_to_points, points_to_normalized,
};

/// A rectangular crop anchor pointing to a specific page and bounding box inside a PDF.
///
/// Bounding box coordinates represent normalized [0.0, 1.0] or point-based coordinates on the page.
#[derive(Debug, Clone, PartialEq)]
pub struct PdfCropAnchor {
    /// Relative or absolute path to the PDF file.
    pub path: String,
    /// 1-based page number.
    pub page: u32,
    /// X coordinate (left edge) of the bounding box.
    pub x: f32,
    /// Y coordinate (top edge) of the bounding box.
    pub y: f32,
    /// Width of the bounding box.
    pub w: f32,
    /// Height of the bounding box.
    pub h: f32,
}

/// Format a coordinate: whole numbers keep one decimal place, others print as they are.
fn format_coord(v: f32) -> String {
    if v.fract() == 0.0 {
        format!("{v:.1}")
    } else {
        format!("{v}")
    }
}

/// Formats a `PdfCropAnchor` into a frontmatter URI anchor string.
///
/// Format: `path#page=N&bbox=x,y,w,h`
pub fn format_pdf_crop_uri(anchor: &PdfCropAnchor) -> String {
    format!(
        "{}#page={}&bbox={},{},{},{}",
        anchor.path,
        anchor.page,
        format_coord(anchor.x),
        format_coord(anchor.y),
        format_coord(anchor.w),
        format_coord(anchor.h),
    )
}

/// Parses a PDF crop URI into a `PdfCropAnchor`.
///
/// Supports URI formats such as:
/// - `path/to/doc.pdf#page=84&bbox=150.0,220.0,500.0,480.0`
/// - `source: path/to/doc.pdf#page=84&bbox=150.0,220.0,500.0,480.0`
/// - With or without surrounding quotes.
pub fn parse_pdf_crop_uri(uri: &str) -> Option<PdfCropAnchor> {
    let mut s = uri.trim();
    if (s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')) {
        s = s[1..s.len() - 1].trim();
    }
    if let Some(rest) = s.strip_prefix("source:") {
        s = rest.trim();
    }
    if (s.starts_with('"') && s.ends_with('"')) || (s.starts_with('\'') && s.ends_with('\'')) {
        s = s[1..s.len() - 1].trim();
    }

    let (path, fragment) = s.split_once('#')?;
    let path = path.trim();
    if path.is_empty() {
        return None;
    }

    let mut page = None;
    let mut bbox = None;

    for param in fragment.split('&') {
        let (key, val) = param.split_once('=')?;
        match key.trim() {
            "page" => {
                let p: u32 = val.trim().parse().ok()?;
                page = Some(p);
            }
            "bbox" => {
                let parts: Vec<&str> = val.split(',').map(str::trim).collect();
                if parts.len() != 4 {
                    return None;
                }
                let x: f32 = parts[0].parse().ok()?;
                let y: f32 = parts[1].parse().ok()?;
                let w: f32 = parts[2].parse().ok()?;
                let h: f32 = parts[3].parse().ok()?;
                if !x.is_finite() || !y.is_finite() || !w.is_finite() || !h.is_finite() {
                    return None;
                }
                if w < 0.0 || h < 0.0 {
                    return None;
                }
                bbox = Some((x, y, w, h));
            }
            _ => {}
        }
    }

    let page = page?;
    let (x, y, w, h) = bbox?;

    Some(PdfCropAnchor {
        path: path.to_string(),
        page,
        x,
        y,
        w,
        h,
    })
}
