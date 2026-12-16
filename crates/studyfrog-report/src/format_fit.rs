//! The card and question format-fit report (STORY-0329): first-try accuracy per format with its sample size. Pure.
//! Every figure says "for your items, so far", and no comparison is shown below `MIN_ARM_SAMPLE` items per format.

use studyfrog_core::format_compare::MIN_ARM_SAMPLE;
use studyfrog_core::format_fit::{FIT_FORMATS, FitFormat, fit_format_name};

/// One format's first-try record for an item or a deck.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FitArm {
    /// The format.
    pub format: FitFormat,
    /// Scored first tries in this format: the sample size.
    pub n: usize,
    /// Of those, right on the first try.
    pub correct: usize,
}

/// Tally first tries per format, in the fixed format order. A format never used has `n == 0`.
pub fn fit_arms(outcomes: &[(FitFormat, bool)]) -> Vec<FitArm> {
    FIT_FORMATS
        .into_iter()
        .map(|format| {
            let (n, correct) = outcomes
                .iter()
                .filter(|(f, _)| *f == format)
                .fold((0, 0), |(n, c), (_, ok)| (n + 1, c + usize::from(*ok)));
            FitArm { format, n, correct }
        })
        .collect()
}

/// Human name of a format in the copy.
fn label(f: FitFormat) -> &'static str {
    match f {
        FitFormat::Card => "Card",
        FitFormat::Question => "Question",
    }
}

/// One format's line of copy: its sample size, and its first-try accuracy once it has `MIN_ARM_SAMPLE` items.
pub fn fit_line(arm: &FitArm) -> String {
    let name = label(arm.format);
    if arm.n == 0 {
        return format!("{name}: no scored first tries yet.");
    }
    if arm.n < MIN_ARM_SAMPLE {
        return format!(
            "{name}: {} scored first tries so far, not enough yet ({MIN_ARM_SAMPLE} needed). No accuracy is shown.",
            arm.n
        );
    }
    let pct = arm.correct as f64 * 100.0 / arm.n as f64;
    format!(
        "{name}: first-try accuracy {pct:.0}% over {} scored first tries, for your items, so far.",
        arm.n
    )
}

/// The format-fit lines of an item or deck as (format name, copy) rows, in the fixed format order.
pub fn fit_lines(outcomes: &[(FitFormat, bool)]) -> Vec<(String, String)> {
    fit_arms(outcomes)
        .iter()
        .map(|arm| (fit_format_name(arm.format).to_owned(), fit_line(arm)))
        .collect()
}
