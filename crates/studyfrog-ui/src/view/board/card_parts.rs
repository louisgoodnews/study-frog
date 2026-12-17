//! The parts of a board card: its buttons, its editor and the stack picker.
use super::*;

/// Draws the buttons of a board card that move it between columns or up and down, and open it for editing.
pub(in crate::view::board) fn card_buttons(card: &Card, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let t = &card.title;
    let id = card.id;
    let buttons = [
        (
            format!("Pull {t}"),
            BoardMsg::Pull(id),
            "Moves the card to the previous column.",
        ),
        (
            format!("Push {t}"),
            BoardMsg::Push(id),
            "Moves the card to the next column.",
        ),
        (
            format!("Move {t} up"),
            BoardMsg::Shift(id, -1),
            "Moves the card one place up.",
        ),
        (
            format!("Move {t} down"),
            BoardMsg::Shift(id, 1),
            "Moves the card one place down.",
        ),
        (
            format!("Edit {t}"),
            BoardMsg::Open(id),
            "Opens this card for editing.",
        ),
        (
            format!("Delete {t}"),
            BoardMsg::Remove(id),
            "Deletes this card from the board.",
        ),
    ];
    for (label, msg, tip) in buttons {
        if ui.small_button(label).on_hover_text(tip).clicked() {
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
    kit::group(ui, "Edit card", |ui| {
        if let Some(t) = text_field(ui, "Card title", &e.title, "", 1) {
            send(out, BoardMsg::EditTitle(t));
        }
        if let Some(t) = text_field(ui, "Card notes", &e.notes, "", 3) {
            send(out, BoardMsg::EditNotes(t));
        }
        if let Some(t) = text_field(ui, "Estimate (points)", &e.points, "", 1) {
            send(out, BoardMsg::EditPoints(t));
        }
        stack_picker(state, e.stack, ui, out);
        ui.horizontal(|ui| {
            if kit::primary_button(ui, "Save card")
                .on_hover_text("Saves this card.")
                .clicked()
            {
                send(out, BoardMsg::SaveCard);
            }
            if ui
                .button("Close card")
                .on_hover_text("Closes this card.")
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
    let name = stack_name(state, current).unwrap_or_else(|| "No stack".to_owned());
    egui::ComboBox::from_label("Linked stack")
        .selected_text(name)
        .show_ui(ui, |ui| {
            if ui.selectable_label(current.is_none(), "No stack").clicked() {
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
