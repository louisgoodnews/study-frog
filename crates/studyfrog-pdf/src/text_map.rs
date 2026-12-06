//! Mapping of PDF page coordinates to the page as shown, for word boxes.

use crate::PdfBytes;
use crate::error::PdfError;
use crate::text::WordBox;

/// The six numbers of the map from the PDF's own space (points, y up, from the bottom left of the media box)
/// to the page as shown (points, y down, from the top left, with the page's rotation and crop applied).
pub(crate) fn page_transform(bytes: &PdfBytes, page: usize) -> Result<[f64; 6], PdfError> {
    let pdf = hayro::hayro_syntax::Pdf::new(bytes.clone())
        .map_err(|e| PdfError::Invalid(format!("{e:?}")))?;
    let pages = pdf.pages();
    let p = pages.get(page).ok_or(PdfError::NoSuchPage(page))?;
    Ok(p.initial_transform(true).as_coeffs())
}

/// A word box in the page as shown: the two corners of the box, mapped and put in order.
pub(super) fn word_box(text: &str, (x, y, w, h): (f32, f32, f32, f32), m: [f64; 6]) -> WordBox {
    let map = |px: f32, py: f32| {
        let (px, py) = (f64::from(px), f64::from(py));
        (m[0] * px + m[2] * py + m[4], m[1] * px + m[3] * py + m[5])
    };
    let (a, b) = (map(x, y), map(x + w, y + h));
    let (left, right) = (a.0.min(b.0) as f32, a.0.max(b.0) as f32);
    let (top, bottom) = (a.1.min(b.1) as f32, a.1.max(b.1) as f32);
    WordBox {
        text: text.to_owned(),
        x: left,
        y: top,
        width: right - left,
        height: bottom - top,
    }
}
