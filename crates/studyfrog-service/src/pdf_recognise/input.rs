//! The recogniser's input form: the strokes of a page or a selection in page coordinates (points from the
//! top left), grouped into text lines from the top of the page down.

use std::collections::BTreeMap;

use studyfrog_config::pdf_ink::Stroke;
use studyfrog_slm::recogniser::{InputLine, InputPoint, InputStroke};

use super::lines::group_lines;

/// The input for one page or selection, as lines in reading order.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct RecogniserInput {
    /// The lines, page by page, top to bottom.
    pub lines: Vec<InputLine>,
}

/// Collects the strokes of one page (0-based) into lines.
pub fn collect_page(strokes: &[Stroke], page: usize) -> RecogniserInput {
    let picked: Vec<&Stroke> = strokes.iter().filter(|s| s.page == page).collect();
    build(&picked)
}

/// Collects the strokes with these ids into lines. Ids that are not in `strokes` are ignored.
pub fn collect_selection(strokes: &[Stroke], ids: &[u32]) -> RecogniserInput {
    let picked: Vec<&Stroke> = strokes.iter().filter(|s| ids.contains(&s.id)).collect();
    build(&picked)
}

/// Groups the picked strokes into lines on each page, pages in order.
fn build(picked: &[&Stroke]) -> RecogniserInput {
    let mut pages: BTreeMap<usize, Vec<&Stroke>> = BTreeMap::new();
    for &stroke in picked {
        pages.entry(stroke.page).or_default().push(stroke);
    }
    let lines = pages
        .values()
        .flat_map(|page| group_lines(page))
        .map(|line| InputLine {
            strokes: line.into_iter().map(to_stroke).collect(),
        })
        .collect();
    RecogniserInput { lines }
}

/// The input form of one stroke.
fn to_stroke(stroke: &Stroke) -> InputStroke {
    InputStroke {
        points: stroke
            .points
            .iter()
            .map(|p| InputPoint { x: p.x, y: p.y })
            .collect(),
    }
}
