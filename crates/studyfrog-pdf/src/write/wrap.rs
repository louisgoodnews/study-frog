//! Word wrapping for styled Markdown text runs.

use studyfrog_md::blocks::Span;

use super::metrics::measure_str;
use super::primitives::{StyledRun, TextLine};
use super::wrap_parts::{finish_line, span_to_tokens, split_long_word};

/// Wrap a sequence of styled spans into text lines not exceeding `max_width`.
pub fn wrap_spans(
    spans: &[Span],
    max_width: f32,
    font_size: f32,
    line_height: f32,
) -> Vec<TextLine> {
    let mut lines = Vec::new();
    let mut current_runs: Vec<StyledRun> = Vec::new();
    let mut current_w = 0.0;

    for span in spans {
        for (token_text, mut run) in span_to_tokens(span, font_size) {
            let is_space = token_text == " ";
            let token_w = measure_str(&token_text, run.font_size, run.bold, run.code);

            if is_space {
                if !current_runs.is_empty() && current_w + token_w <= max_width {
                    if let Some(last) = current_runs.last_mut().filter(|last| {
                        last.font_size == run.font_size
                            && last.bold == run.bold
                            && last.code == run.code
                    }) {
                        last.text.push(' ');
                        last.width += token_w;
                        current_w += token_w;
                        continue;
                    }
                    run.text = token_text;
                    run.width = token_w;
                    current_w += token_w;
                    current_runs.push(run);
                }
                continue;
            }

            if current_w + token_w <= max_width {
                run.text = token_text;
                run.width = token_w;
                current_w += token_w;
                current_runs.push(run);
            } else if current_w > 0.0 {
                finish_line(&mut current_runs, &mut lines, line_height);
                current_w = 0.0;
                if token_w <= max_width {
                    run.text = token_text;
                    run.width = token_w;
                    current_w = token_w;
                    current_runs.push(run);
                } else {
                    for chunk in
                        split_long_word(&token_text, run.font_size, run.bold, run.code, max_width)
                    {
                        let cw = measure_str(&chunk, run.font_size, run.bold, run.code);
                        let mut crun = run.clone();
                        crun.text = chunk;
                        crun.width = cw;
                        current_runs.push(crun);
                        finish_line(&mut current_runs, &mut lines, line_height);
                    }
                }
            } else {
                for chunk in
                    split_long_word(&token_text, run.font_size, run.bold, run.code, max_width)
                {
                    let cw = measure_str(&chunk, run.font_size, run.bold, run.code);
                    let mut crun = run.clone();
                    crun.text = chunk;
                    crun.width = cw;
                    current_runs.push(crun);
                    finish_line(&mut current_runs, &mut lines, line_height);
                }
            }
        }
    }

    finish_line(&mut current_runs, &mut lines, line_height);
    lines
}
