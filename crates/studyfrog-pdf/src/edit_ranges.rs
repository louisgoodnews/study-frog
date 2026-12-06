//! Page ranges typed by a person (such as `1-3, 5`) and extraction of those pages.

use crate::PdfBytes;
use crate::edit::{PageSpec, pdf_build};
use crate::error::PdfError;

/// Ranges such as `1-3, 5` (pages counted from 1) as 0-based inclusive ranges; each must lie inside
/// `1..=page_count`.
pub fn parse_page_ranges(text: &str, page_count: usize) -> Result<Vec<(usize, usize)>, String> {
    let mut out = Vec::new();
    for part in text.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        let (a, b) = part
            .split_once('-')
            .map_or((part, part), |(a, b)| (a.trim(), b.trim()));
        let num = |s: &str| {
            s.parse::<usize>()
                .map_err(|_| format!("\"{part}\" is not a page or a range like 2-5"))
        };
        let (a, b) = (num(a)?, num(b)?);
        if a == 0 || b < a || b > page_count {
            return Err(format!("\"{part}\" is outside the pages 1 to {page_count}"));
        }
        out.push((a - 1, b - 1));
    }
    if out.is_empty() {
        return Err("Type the pages to keep, for example 1-3, 7".to_owned());
    }
    Ok(out)
}

/// Pages `ranges` of one file, in order, as a new PDF.
pub fn pdf_extract_ranges(
    bytes: &PdfBytes,
    ranges: &[(usize, usize)],
) -> Result<Vec<u8>, PdfError> {
    let plan: Vec<PageSpec> = ranges
        .iter()
        .flat_map(|(a, b)| {
            (*a..=*b).map(|page| PageSpec {
                source: 0,
                page,
                rotate: 0,
            })
        })
        .collect();
    pdf_build(std::slice::from_ref(bytes), &plan)
}
