//! In-rehearsal edit dialog: quick edits for prompt, answer, title, and tags.
use crate::msg::MsgBrowse;

use eframe::egui::{self, RichText};
use studyfrog_service::create_more::NewKind;

use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::rehearsal_edit::{EditCardModal, RehearsalEditMsg};
use crate::state::State;
use crate::view::icons::{Glyph, icon_button};
use crate::view::kit;
use crate::view::widgets::text_field;

/// Pushes a rehearsal edit message onto the output.
fn send(out: &mut Vec<Msg>, m: RehearsalEditMsg) {
    out.push(Msg::RehearsalEdit(m));
}

/// Draws the edit dialog for a card, question, note or stack, and saves on Ctrl+Enter when the title is filled in.
pub fn draw(state: &State, f: &EditCardModal, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let l = |k| label(&state.lang, k);
    let save_pressed =
        ui.input(|i| (i.modifiers.command || i.modifiers.ctrl) && i.key_pressed(egui::Key::Enter));
    if save_pressed && !f.busy && !f.title.trim().is_empty() {
        send(out, RehearsalEditMsg::Save);
    }

    header(f, &state.lang, ui, out);
    ui.add_space(8.0);

    if let Some(err) = &f.error {
        ui.colored_label(crate::theme::palette_of(ui).danger, err);
        ui.add_space(4.0);
    }

    let (lbl, hint) = (l("ui-modals-title"), l("ui-modals-edit-title-hint"));
    if let Some(t) = text_field(ui, &lbl, &f.title, &hint, 1) {
        send(out, RehearsalEditMsg::EditTitle(t));
    }
    ui.add_space(6.0);

    let prompt_key = match f.kind {
        NewKind::Card => "ui-modals-front",
        NewKind::Question => "ui-modals-prompt",
        _ => "ui-modals-body",
    };
    let (lbl, hint) = (l(prompt_key), l("ui-modals-edit-prompt-hint"));
    if let Some(t) = text_field(ui, &lbl, &f.text, &hint, 6) {
        send(out, RehearsalEditMsg::EditText(t));
    }
    ui.add_space(6.0);

    if f.kind == NewKind::Card || f.kind == NewKind::Question {
        let answer_key = if f.kind == NewKind::Card {
            "ui-modals-back"
        } else {
            "ui-modals-reference-answer"
        };
        let (lbl, hint) = (l(answer_key), l("ui-modals-edit-answer-hint"));
        if let Some(a) = text_field(ui, &lbl, &f.answer, &hint, 6) {
            send(out, RehearsalEditMsg::EditAnswer(a));
        }
        ui.add_space(6.0);
    }

    let (lbl, hint) = (l("ui-modals-tags"), l("ui-modals-edit-tags-hint"));
    if let Some(t) = text_field(ui, &lbl, &f.tags, &hint, 1) {
        send(out, RehearsalEditMsg::EditTags(t));
    }
    ui.add_space(12.0);

    footer(f, &state.lang, ui, out);
}

/// Draws the dialog heading for the item kind, with a close button and a button that opens the item in the full editor.
fn header(f: &EditCardModal, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let l = |k| label(lang, k);
    let heading_key = match f.kind {
        NewKind::Card => "ui-modals-edit-card",
        NewKind::Question => "ui-modals-edit-question",
        NewKind::Note => "ui-modals-edit-note",
        NewKind::Stack => "ui-modals-edit-stack",
    };
    ui.horizontal(|ui| {
        let sz = crate::typo::size(ui, crate::typo::Tier::Heading);
        ui.label(RichText::new(l(heading_key)).size(sz).strong());
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            if icon_button(ui, Glyph::Close, &l("ui-modals-close"), false).clicked() {
                send(out, RehearsalEditMsg::Close);
            }
            if ui
                .small_button(l("ui-modals-edit-open-full"))
                .on_hover_text(l("ui-modals-edit-open-full-hint"))
                .clicked()
            {
                let uid = f.uid;
                send(out, RehearsalEditMsg::Close);
                out.push(Msg::Browse(MsgBrowse::OpenItem(uid)));
            }
        });
    });
}

/// Draws the hint for the keys, and the Save changes and Cancel buttons.
fn footer(f: &EditCardModal, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let l = |k| label(lang, k);
    ui.horizontal(|ui| {
        ui.weak(l("ui-modals-edit-keys-hint"));
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            let can_save = !f.busy && !f.title.trim().is_empty();
            let key = if f.busy {
                "ui-modals-edit-saving"
            } else {
                "ui-modals-edit-save"
            };
            let save_btn = |ui: &mut egui::Ui| {
                kit::primary_button(ui, &l(key)).on_hover_text(l("ui-modals-edit-save-hint"))
            };
            if ui.add_enabled(can_save, save_btn).clicked() {
                send(out, RehearsalEditMsg::Save);
            }
            if ui
                .button(l("common-cancel"))
                .on_hover_text(l("ui-modals-close-no-change-hint"))
                .clicked()
            {
                send(out, RehearsalEditMsg::Close);
            }
        });
    });
}
