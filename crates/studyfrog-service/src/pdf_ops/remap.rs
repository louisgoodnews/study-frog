//! Moves the user's marks onto the pages of a new PDF, following the page plan.

use studyfrog_config::pdf_marks::{MarkKind, PdfMark, mark_rgb};
use studyfrog_pdf::annotate::{Mark, MarkKind as PdfKind};
use studyfrog_pdf::edit::PageSpec;
use studyfrog_pdf::render::PageRect;

/// The marks of the first source on the pages of the result.
pub(super) fn remap(marks: &[PdfMark], plan: &[PageSpec]) -> Vec<Mark> {
    let mut out = Vec::new();
    for m in marks {
        let places = plan
            .iter()
            .enumerate()
            .filter(|(_, s)| s.source == 0 && s.page == m.page);
        for (i, _) in places {
            out.push(Mark {
                page: i,
                kind: if m.kind == MarkKind::Note {
                    PdfKind::Note
                } else {
                    PdfKind::Highlight
                },
                rects: m
                    .rects
                    .iter()
                    .map(|r| PageRect {
                        x: r.x,
                        y: r.y,
                        width: r.width,
                        height: r.height,
                    })
                    .collect(),
                color: mark_rgb(&m.color),
                contents: if m.note.is_empty() {
                    m.covered.clone()
                } else {
                    m.note.clone()
                },
            });
        }
    }
    out
}
