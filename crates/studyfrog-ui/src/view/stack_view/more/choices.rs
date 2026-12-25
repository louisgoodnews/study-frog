//! The format and presentation choices of the stack overflow menu.
use super::super::*;
use crate::model::ui_language::{LangState, label};

/// The format-comparison switch of this deck (STORY-0260). Off by default; the switch is the user's own choice.
pub(super) fn format_switch_item(
    lang: &LangState,
    stack: &StackRow,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let on = stack.format_comparison;
    let key = if on {
        "ui-items-more-format-on"
    } else {
        "ui-items-more-format-off"
    };
    if ui
        .selectable_label(on, label(lang, key))
        .on_hover_text(label(lang, "ui-items-more-format-hint"))
        .clicked()
    {
        let msg = crate::stack_view_ui::format_switch::FormatMsg::Set(stack.folder.clone(), !on);
        send(out, StackViewMsg::FormatSwitch(msg));
        ui.close();
    }
}

/// The presentation choice of this deck. Text first is the default; the cards show no diagram yet.
pub(super) fn presentation_menu(
    lang: &LangState,
    stack: &StackRow,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    use studyfrog_core::presentation::{Presentation, presentation_or_default};
    let current = presentation_or_default(stack.presentation);
    ui.menu_button(label(lang, "ui-items-more-presentation"), |ui| {
        for (p, label_key, hover_key) in [
            (
                Presentation::TextFirst,
                "ui-items-more-pres-text-first",
                "ui-items-more-pres-text-first-hint",
            ),
            (
                Presentation::TextDiagram,
                "ui-items-more-pres-text-diagram",
                "ui-items-more-pres-text-diagram-hint",
            ),
        ] {
            if ui
                .selectable_label(current == p, label(lang, label_key))
                .on_hover_text(label(lang, hover_key))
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
    .on_hover_text(label(lang, "ui-items-more-pres-hint"));
}
