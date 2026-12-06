//! Token and line helpers used by the word wrapper.

use studyfrog_md::blocks::Span;

use super::metrics::{char_width, measure_str};
use super::palette::{COLOR_LINK, COLOR_TEXT_BODY, hue_to_rgb};
use super::primitives::{StyledRun, TextLine};

/// Break a long word across multiple runs so that no part exceeds `max_width`.
pub(super) fn split_long_word(
    word: &str,
    size: f32,
    bold: bool,
    mono: bool,
    max_w: f32,
) -> Vec<String> {
    let mut chunks = Vec::new();
    let mut current = String::new();
    let mut current_w = 0.0;
    for c in word.chars() {
        let cw = char_width(c, size, bold, mono);
        if current_w + cw > max_w && !current.is_empty() {
            chunks.push(current);
            current = String::new();
            current_w = 0.0;
        }
        current.push(c);
        current_w += cw;
    }
    if !current.is_empty() {
        chunks.push(current);
    }
    chunks
}

/// Convert a Markdown [`Span`] into individual word tokens with style.
pub(super) fn span_to_tokens(span: &Span, base_size: f32) -> Vec<(String, StyledRun)> {
    let is_code = span.style.code;
    let size = if is_code {
        (base_size * 0.85).max(7.0)
    } else {
        base_size
    };
    let color = if span.link.is_some() {
        COLOR_LINK
    } else if let Some(hue) = span.style.color {
        hue_to_rgb(hue)
    } else {
        COLOR_TEXT_BODY
    };
    let base_run = StyledRun {
        text: String::new(),
        bold: span.style.bold,
        italic: span.style.italic,
        underline: span.style.underline,
        strike: span.style.strike,
        code: is_code,
        color,
        font_size: size,
        width: 0.0,
        link: span.link.clone(),
    };

    let mut tokens = Vec::new();
    let words = span.text.split(' ');
    for (i, word) in words.enumerate() {
        if i > 0 {
            tokens.push((" ".to_string(), base_run.clone()));
        }
        if !word.is_empty() {
            tokens.push((word.to_string(), base_run.clone()));
        }
    }
    tokens
}

/// Close the current line: trim its trailing space and move its runs into `lines`.
pub(super) fn finish_line(runs: &mut Vec<StyledRun>, lines: &mut Vec<TextLine>, lh: f32) {
    if runs.is_empty() {
        return;
    }
    // Trim trailing whitespace from last run
    if let Some(last) = runs.last_mut() {
        let trimmed = last.text.trim_end();
        if trimmed.len() != last.text.len() {
            last.text = trimmed.to_string();
            last.width = measure_str(&last.text, last.font_size, last.bold, last.code);
        }
    }
    lines.push(TextLine {
        x: 0.0,
        y: 0.0,
        runs: std::mem::take(runs),
        height: lh,
        baseline: lh * 0.75,
    });
}
