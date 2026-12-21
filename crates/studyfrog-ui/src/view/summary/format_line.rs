//! The end-of-run format suggestion (STORY-0329 criterion 7, DEC-0079, DEC-0135): one line, with both first-try
//! accuracies and sample sizes.

use super::*;
use crate::model::ui_language::{label, label_args};
use studyfrog_core::format_fit::FitFormat;

/// The format's name in the catalogue.
fn format_name(state: &State, format: FitFormat) -> String {
    let key = match format {
        FitFormat::Card => "summary-format-card",
        FitFormat::Question => "summary-format-question",
    };
    label(&state.lang, key).into_owned()
}

/// Shows the suggestion when the run has one. Nothing is drawn otherwise.
pub(super) fn line(state: &State, run: &RunView, ui: &mut egui::Ui) {
    let Some(s) = &run.format_suggestion else {
        return;
    };
    let text = label_args(
        &state.lang,
        "summary-format-suggestion",
        &[
            ("to", &format_name(state, s.to)),
            ("from", &format_name(state, s.from)),
            (
                "converted",
                &format!("{:.0}", s.suggestion.converted_accuracy * 100.0),
            ),
            (
                "original",
                &format!("{:.0}", s.suggestion.original_accuracy * 100.0),
            ),
            ("converted-count", &s.suggestion.converted_n.to_string()),
            ("original-count", &s.suggestion.original_n.to_string()),
        ],
    );
    ui.label(RichText::new(text).weak());
}
