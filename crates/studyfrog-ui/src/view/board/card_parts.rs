//! The parts of a board card: its buttons, its editor and the stack picker.
use super::*;
use crate::model::ui_language::label;
use crate::view::image::placeholder;

/// Draws the buttons of a board card that move it between columns or up and down, and open it for editing.
pub(in crate::view::board) fn card_buttons(card: &Card, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &card.title;
    let id = card.id;
    let buttons = [
        (
            "calendar-board-pull",
            "calendar-board-pull-hint",
            BoardMsg::Pull(id),
        ),
        (
            "calendar-board-push",
            "calendar-board-push-hint",
            BoardMsg::Push(id),
        ),
        (
            "calendar-board-move-up",
            "calendar-board-move-up-hint",
            BoardMsg::Shift(id, -1),
        ),
        (
            "calendar-board-move-down",
            "calendar-board-move-down-hint",
            BoardMsg::Shift(id, 1),
        ),
        (
            "calendar-board-edit",
            "calendar-board-edit-hint",
            BoardMsg::Open(id),
        ),
        (
            "calendar-board-delete",
            "calendar-board-delete-hint",
            BoardMsg::Remove(id),
        ),
    ];
    for (key, tip_key, msg) in buttons {
        let text = placeholder(key, &[("title", t)]);
        let tip = placeholder(tip_key, &[]);
        if ui.small_button(text).on_hover_text(tip).clicked() {
            send(out, msg);
        }
    }
}

/// Draws the editing group for a board card with its title, notes, estimate, linked stack and save and close buttons.
pub(in crate::view::board) fn card_editor(
    state: &State,
    e: &CardEdit,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let lang = &state.lang;
    kit::group(ui, &label(lang, "calendar-board-edit-card"), |ui| {
        if let Some(t) = text_field(
            ui,
            &label(lang, "calendar-board-card-title"),
            &e.title,
            "",
            1,
        ) {
            send(out, BoardMsg::EditTitle(t));
        }
        if let Some(t) = text_field(
            ui,
            &label(lang, "calendar-board-card-notes"),
            &e.notes,
            "",
            3,
        ) {
            send(out, BoardMsg::EditNotes(t));
        }
        if let Some(t) = text_field(
            ui,
            &label(lang, "calendar-board-estimate-points"),
            &e.points,
            "",
            1,
        ) {
            send(out, BoardMsg::EditPoints(t));
        }
        stack_picker(state, e.stack, ui, out);
        ui.horizontal(|ui| {
            if kit::primary_button(ui, &label(lang, "calendar-board-save-card"))
                .on_hover_text(label(lang, "calendar-board-save-card-hint"))
                .clicked()
            {
                send(out, BoardMsg::SaveCard);
            }
            if ui
                .button(label(lang, "calendar-board-close-card"))
                .on_hover_text(label(lang, "calendar-board-close-card-hint"))
                .clicked()
            {
                send(out, BoardMsg::CloseCard);
            }
        });
    });
}

/// Draws the drop-down that links a board card to a stack, or to none.
pub(in crate::view::board) fn stack_picker(
    state: &State,
    current: Option<Uid>,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let stacks = state
        .vault
        .as_ref()
        .map(|v| v.overview.stacks.as_slice())
        .unwrap_or_default();
    let no_stack = label(&state.lang, "calendar-board-no-stack");
    let name = stack_name(state, current).unwrap_or_else(|| no_stack.as_ref().to_owned());
    egui::ComboBox::from_label(label(&state.lang, "calendar-board-linked-stack"))
        .selected_text(name)
        .show_ui(ui, |ui| {
            if ui.selectable_label(current.is_none(), no_stack).clicked() {
                send(out, BoardMsg::EditStack(None));
            }
            for s in stacks {
                if ui
                    .selectable_label(current == Some(s.uid), &s.title)
                    .clicked()
                {
                    send(out, BoardMsg::EditStack(Some(s.uid)));
                }
            }
        });
}
