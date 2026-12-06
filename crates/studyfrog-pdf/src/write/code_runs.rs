//! Token runs and line wrapping for syntax-highlighted code blocks.

use studyfrog_md::highlight::{Kind, Token};

use super::metrics::measure_str;
use super::palette::token_kind_color;
use super::primitives::StyledRun;

/// Font size of code text in points.
const CODE_FONT_SIZE: f32 = 8.5;

/// Split a code text into lines of styled runs, one list of runs per source line.
pub(super) fn split_token_runs(text: &str, tokens: &[Token]) -> Vec<Vec<StyledRun>> {
    let mut lines = Vec::new();
    let mut current_line = Vec::new();
    let mut offset = 0;

    let mut process_span = |slice: &str, kind: Kind| {
        let is_kw = kind == Kind::Keyword;
        let is_cm = kind == Kind::Comment;
        let color = token_kind_color(kind);
        let mut parts = slice.split('\n').peekable();
        while let Some(part) = parts.next() {
            if !part.is_empty() {
                current_line.push(StyledRun {
                    text: part.to_string(),
                    bold: is_kw,
                    italic: is_cm,
                    underline: false,
                    strike: false,
                    code: true,
                    color,
                    font_size: CODE_FONT_SIZE,
                    width: measure_str(part, CODE_FONT_SIZE, is_kw, true),
                    link: None,
                });
            }
            if parts.peek().is_some() {
                lines.push(std::mem::take(&mut current_line));
            }
        }
    };

    if tokens.is_empty() {
        process_span(text, Kind::Plain);
    } else {
        for token in tokens {
            let end = (offset + token.len).min(text.len());
            let slice = &text[offset..end];
            process_span(slice, token.kind);
            offset = end;
        }
    }
    if !current_line.is_empty() || lines.is_empty() {
        lines.push(current_line);
    }
    lines
}

/// Convert raw code runs into wrapped lines that do not exceed the box inner width.
pub(super) fn wrap_code_lines(raw_lines: Vec<Vec<StyledRun>>, inner_w: f32) -> Vec<Vec<StyledRun>> {
    let mut wrapped = Vec::new();
    for line in raw_lines {
        let total_w: f32 = line.iter().map(|r| r.width).sum();
        if total_w <= inner_w {
            wrapped.push(line);
            continue;
        }
        let mut cur_line = Vec::new();
        let mut cur_w = 0.0;
        for run in line {
            if cur_w + run.width <= inner_w {
                cur_w += run.width;
                cur_line.push(run);
            } else {
                for c in run.text.chars() {
                    let cw = measure_str(&c.to_string(), run.font_size, run.bold, true);
                    if cur_w + cw > inner_w && !cur_line.is_empty() {
                        wrapped.push(std::mem::take(&mut cur_line));
                        cur_w = 0.0;
                    }
                    if let Some(last) = cur_line.last_mut() {
                        last.text.push(c);
                        last.width += cw;
                    } else {
                        let mut new_run = run.clone();
                        new_run.text = c.to_string();
                        new_run.width = cw;
                        cur_line.push(new_run);
                    }
                    cur_w += cw;
                }
            }
        }
        if !cur_line.is_empty() {
            wrapped.push(cur_line);
        }
    }
    wrapped
}
