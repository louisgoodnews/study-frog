//! Converting handwriting with a recogniser (STORY-0267): every line is read by the recogniser, and the texts
//! are joined as Markdown lines, top to bottom. Makes no network call. The caller runs it on a worker thread.
//! When no recogniser can run, the caller offers manual entry instead (DEC-0049, option 7).

mod input;
mod lines;

use studyfrog_config::pdf_ink::Stroke;
use studyfrog_slm::recogniser::{RecogniseError, Recogniser};

pub use input::{RecogniserInput, collect_page, collect_selection};

/// Reads every line of the input. Lines that read as blank are dropped; the rest are joined with newlines.
pub fn convert_input(
    input: &RecogniserInput,
    recogniser: &dyn Recogniser,
) -> Result<String, RecogniseError> {
    if input.lines.is_empty() {
        return Err(RecogniseError::NoInk);
    }
    let mut texts = Vec::new();
    for line in &input.lines {
        let text = recogniser.recognise_line(line)?;
        let text = text.trim();
        if !text.is_empty() {
            texts.push(text.to_owned());
        }
    }
    Ok(texts.join("\n"))
}

/// Converts the strokes of one page (0-based). Refused with no ink when the page has no strokes.
pub fn convert_page(
    strokes: &[Stroke],
    page: usize,
    recogniser: &dyn Recogniser,
) -> Result<String, RecogniseError> {
    convert_input(&collect_page(strokes, page), recogniser)
}

/// Converts the strokes with these ids, which may be on several pages.
pub fn convert_selection(
    strokes: &[Stroke],
    ids: &[u32],
    recogniser: &dyn Recogniser,
) -> Result<String, RecogniseError> {
    convert_input(&collect_selection(strokes, ids), recogniser)
}
