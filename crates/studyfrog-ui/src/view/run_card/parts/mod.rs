//! Parts of the rehearsal card: the reveal and mark controls and the source link.
use super::*;
use crate::view::help::{tr, tr_args, tr_lang};

mod answer;
mod case;
mod convert;

use case::is_case_item;
pub(super) use case::{case_controls, case_result};

/// The row of marks (the three difficulties, one chosen), with an Edit button for the item on screen.
pub(super) fn mark_row(
    run: &RunView,
    lang: &crate::model::ui_language::LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let chosen = crate::review::current_mark(run);
    ui.horizontal(|ui| {
        ui.weak(tr_lang(lang, "ui-misc-mark-row-label"));
        for (difficulty, key, _) in MARKS {
            if ui
                .selectable_label(chosen == Some(difficulty), tr_lang(lang, key))
                .on_hover_text(crate::view::tips::mark(difficulty))
                .clicked()
            {
                act(out, Action::Mark(difficulty));
            }
        }
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if let Some(uid) = current_item(&run.session)
                && ui
                    .small_button(tr_lang(lang, "ui-misc-edit"))
                    .on_hover_text(tr_lang(lang, "ui-misc-edit-hint"))
                    .clicked()
            {
                out.push(Msg::RehearsalEdit(
                    crate::rehearsal_edit::RehearsalEditMsg::Open(uid),
                ));
            }
        });
    });
}

/// The source link of a rehearsal item made from a PDF page.
pub(super) fn source_link(content: &ItemContent, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if let Some(source) = &content.source {
        crate::view::pdf_split::source_link(source, ui, out);
    }
}

/// Draws the answer field when the item is typed, and it is neither a case study nor a choice item.
pub(super) fn reveal_controls(
    run: &RunView,
    lang: &crate::model::ui_language::LangState,
    ready: bool,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let answering = is_item_typed(run) && !is_case_item(run) && !super::choice::pending(run);
    if answering {
        answer::draw(run, lang, ready, ui, out);
    }
}

/// The reveal buttons: Show answer and Skip, centred on the card's width. The row's width is measured on one frame
/// and used to centre it on the next.
pub(super) fn reveal_buttons(
    run: &RunView,
    lang: &crate::model::ui_language::LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let answering = is_item_typed(run) && !is_case_item(run);
    let id = ui.scope_id().with("reveal-row-width");
    let measured: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
    let offset = ((ui.available_width() - measured) / 2.0).max(0.0);
    ui.horizontal(|ui| {
        ui.add_space(offset);
        let row = ui.scope(|ui| {
            let key = if answering {
                "ui-misc-run-show-answer-skip"
            } else {
                "ui-misc-run-show-answer"
            };
            let label = tr_lang(lang, key);
            let show = if answering {
                ui.button(label)
                    .on_hover_text(crate::view::tips::show_answer())
            } else {
                kit::primary_button(ui, &label).on_hover_text(crate::view::tips::show_answer())
            };
            if show.clicked() {
                act(out, Action::Flip);
            }
            if ui
                .button(tr_lang(lang, "ui-misc-run-skip"))
                .on_hover_text(crate::view::tips::skip())
                .clicked()
            {
                act(out, Action::Skip);
            }
            convert::button(run, lang, ui, out);
        });
        ui.data_mut(|d| d.insert_temp(id, row.response.rect.width()));
    });
}

/// The line above the rating button that matches the previous rating: "Last: <word>" in the colour of its
/// difficulty. The other buttons have no line.
pub(super) fn last_time_line(
    p: &crate::theme::Palette,
    previous: Option<Rating>,
    rating: Rating,
    size: f32,
) -> Option<RichText> {
    match previous {
        Some(r) if r == rating => {
            let (key, mark) = previous_mark(p, rating);
            let word = tr(key);
            Some(
                RichText::new(tr_args("ui-misc-run-last-mark", &[("mark", &word)]))
                    .size(size)
                    .color(mark)
                    .strong(),
            )
        }
        _ => None,
    }
}

/// The difficulty word key a previous rating stands for, and its colour: difficult in red, medium in orange,
/// easy (and good) in green. The word is shown with the colour, so colour is not the only cue (STORY-0196).
fn previous_mark(p: &crate::theme::Palette, rating: Rating) -> (&'static str, Color32) {
    match rating {
        Rating::Again => ("ui-misc-mark-word-difficult", p.danger),
        Rating::Hard => ("ui-misc-mark-word-medium", p.warning),
        Rating::Good | Rating::Easy => ("ui-misc-mark-word-easy", p.success),
    }
}
