//! The format and presentation choices of the stack overflow menu.
use super::super::*;

/// The format-comparison switch of this deck (STORY-0260). Off by default; the switch is the user's own choice.
pub(super) fn format_switch_item(stack: &StackRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let on = stack.format_comparison;
    let label = if on {
        "Format comparison: on"
    } else {
        "Format comparison: off"
    };
    if ui
        .selectable_label(on, label)
        .on_hover_text(
            "Presents each item of this deck in one of the formats and compares them. Off by default.",
        )
        .clicked()
    {
        let msg = crate::stack_view_ui::format_switch::FormatMsg::Set(stack.folder.clone(), !on);
        send(out, StackViewMsg::FormatSwitch(msg));
        ui.close();
    }
}

/// The presentation choice of this deck. Text first is the default; the cards show no diagram yet.
pub(super) fn presentation_menu(stack: &StackRow, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    use studyfrog_core::presentation::{Presentation, presentation_or_default};
    let current = presentation_or_default(stack.presentation);
    ui.menu_button("Presentation", |ui| {
        for (p, label, hover) in [
            (
                Presentation::TextFirst,
                "Text first",
                "Cards show their text (the default).",
            ),
            (
                Presentation::TextDiagram,
                "Text with a diagram",
                "Saved for this deck. The cards do not show a diagram yet.",
            ),
        ] {
            if ui
                .selectable_label(current == p, label)
                .on_hover_text(hover)
                .clicked()
            {
                let msg = crate::stack_view_ui::presentation::PresentationMsg::Set(
                    stack.folder.clone(),
                    p,
                );
                send(out, StackViewMsg::Presentation(msg));
                ui.close();
            }
        }
    })
    .response
    .on_hover_text("How this deck is presented. You choose it; the app does not.");
}
