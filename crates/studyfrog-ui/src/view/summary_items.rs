//! One card of the run review: how the item went and what the program suggests.
use crate::msg::MsgRehearsal;

use eframe::egui::{self, RichText};
use studyfrog_core::review::Rating;
use studyfrog_rehearsal::reading::{Reason, Suggestion};

use crate::msg::Msg;
use crate::review::ReviewRow;
use crate::run_state::RunView;
use crate::theme::palette_of;
use crate::view::kit;
use crate::view::reports::i18n::{text, text_args};
use crate::view::run_card::hint::{changed_note, saved_rating};
use crate::view::summary::{mark_name, rating_name, rating_text, verdict_label};

/// The title, the previous rating, your mark, your rating, the answer match and the suggestion.
pub fn card(
    run: &RunView,
    row: &ReviewRow,
    updates: bool,
    lang: &crate::model::ui_language::LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let p = palette_of(ui);
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.style_mut().wrap_mode = Some(egui::TextWrapMode::Wrap);
        ui.label(RichText::new(&row.title).strong());
        if let Some(note) = super::run_card::hint::review_line(run, lang, row.item, row.rated) {
            ui.label(RichText::new(note).strong());
        }
        ui.horizontal_wrapped(|ui| {
            ui.label(text_args(
                lang,
                "summary-item-prev-rating",
                &[("rating", rating_text(row.previous))],
            ));
            let mark = mark_name(row.marked);
            ui.label(text_args(
                lang,
                "summary-item-your-mark",
                &[("mark", &mark)],
            ));
            ui.label(text_args(
                lang,
                "summary-item-your-rating",
                &[("rating", rating_text(row.rated))],
            ));
            if row.suggestion.is_none() {
                ui.label(text_args(
                    lang,
                    "summary-item-suggested-rating",
                    &[("rating", rating_text(row.rated))],
                ));
                if let Some((words, tenths)) = row.reading {
                    let (w, sec) = (
                        words.to_string(),
                        format!("{:.1}", f64::from(tenths) / 10.0),
                    );
                    ui.weak(text_args(
                        lang,
                        "summary-item-reading",
                        &[("words", &w), ("seconds", &sec)],
                    ));
                }
            }
            if let Some((pct, v)) = row.answer_match {
                let colour = crate::view::summary::verdict_color(&p, v);
                kit::pill(ui, &format!("{pct} % ({})", verdict_label(v)), colour);
            }
        });
        if let (Some(s), Some(rated)) = (row.suggestion, row.rated) {
            ui.add_space(4.0);
            ui.label(
                RichText::new(text_args(
                    lang,
                    "summary-item-suggested-rating",
                    &[("rating", rating_name(s.rating))],
                ))
                .strong(),
            );
            suggestion(run, row, (s, rated, updates), lang, ui, out);
        }
    });
}

/// Draws a suggested rating change for a review: why it was suggested, the reading time, and a button to apply the change unless it was applied already.
fn suggestion(
    run: &RunView,
    row: &ReviewRow,
    (s, rated, updates): (Suggestion, Rating, bool),
    lang: &crate::model::ui_language::LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if let Some(note) = changed_note(run, lang, row.item) {
        ui.weak(note);
    }
    let reason_key = match s.reason {
        Reason::KnownAndFast => "summary-reason-known-fast",
        Reason::NewAndFast => "summary-reason-new-fast",
        Reason::Slow => "summary-reason-slow",
        Reason::MarkedDifficult => "summary-reason-marked-difficult",
        Reason::MarkedEasy => "summary-reason-marked-easy",
    };
    ui.label(text(lang, reason_key));
    if let Some((words, tenths)) = row.reading {
        let (w, sec) = (
            words.to_string(),
            format!("{:.1}", f64::from(tenths) / 10.0),
        );
        ui.weak(text_args(
            lang,
            "summary-item-reading",
            &[("words", &w), ("seconds", &sec)],
        ));
    }
    if !updates {
        return;
    }
    let rating = rating_name(s.rating);
    if run.applied.contains(&row.item) {
        ui.label(text_args(
            lang,
            "summary-item-changed-to",
            &[("rating", rating)],
        ));
    } else if ui
        .button(text_args(
            lang,
            "summary-item-change-button",
            &[("title", &row.title), ("rating", rating)],
        ))
        .on_hover_text(text(lang, "summary-item-change-hint"))
        .clicked()
    {
        out.push(Msg::Rehearsal(MsgRehearsal::ApplySuggestion {
            item: row.item,
            expected: saved_rating(run, row.item, rated),
            to: s.rating,
        }));
    }
}
