//! The tab bar of a stack's page: which tabs show, the More menu, and the Left and Right keys.

use super::*;
use crate::model::ui_language::label;

/// The width given to each tab in the tab bar, in points.
const TAB_WIDTH: f32 = 84.0;

/// The width reserved for the More menu in the tab bar, in points.
const MORE_WIDTH: f32 = 70.0;

/// Queues one stack view message.
pub(super) fn send(out: &mut Vec<Msg>, m: StackViewMsg) {
    out.push(Msg::Library(LibraryMsg::Stack(m)));
}

/// How many tabs show in the bar for `width`, always the current one among them; the others go into More.
fn shown_tabs(width: f32, current: StackTab) -> Vec<StackTab> {
    let fit = (((width - MORE_WIDTH) / TAB_WIDTH).floor() as usize).max(1);
    if fit >= TABS.len() {
        return TABS.iter().map(|(t, _, _)| *t).collect();
    }
    let mut shown: Vec<StackTab> = TABS.iter().take(fit).map(|(t, _, _)| *t).collect();
    if !shown.contains(&current) {
        shown.pop();
        shown.push(current);
    }
    shown
}

/// The tab bar with a More menu for the tabs that do not fit, and the keys Left and Right.
pub(super) fn tab_bar(state: &State, folder: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let current = tab_of(&state.app, folder);
    let shown = shown_tabs(ui.available_width(), current);
    let s = style_of(&palette_of(ui));
    ui.horizontal(|ui| {
        let show_hint = label(lang, "ui-items-tabbar-show-hint");
        for (tab, _, tab_key) in TABS.iter().filter(|(t, _, _)| shown.contains(t)) {
            let selected = *tab == current;
            let p = palette_of(ui);
            let text = if selected { p.accent } else { p.text };
            let fill = if selected { s.rail_active } else { s.rail };
            let tab_name = label(lang, tab_key);
            let button = egui::Button::new(RichText::new(tab_name.as_ref()).color(text)).fill(fill);
            if ui.add(button).on_hover_text(show_hint.as_ref()).clicked() {
                send(out, StackViewMsg::Select(*tab));
            }
        }
        if shown.len() < TABS.len() {
            ui.menu_button(label(lang, "ui-items-tabbar-more"), |ui| {
                for (tab, _, tab_key) in TABS.iter().filter(|(t, _, _)| !shown.contains(t)) {
                    let tab_name = label(lang, tab_key);
                    if ui
                        .button(tab_name.as_ref())
                        .on_hover_text(show_hint.as_ref())
                        .clicked()
                    {
                        send(out, StackViewMsg::Select(*tab));
                        ui.close();
                    }
                }
            })
            .response
            .on_hover_text(label(lang, "ui-items-more-options-hint"));
        }
    });
    if ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    for (key, by) in [(Key::ArrowLeft, -1), (Key::ArrowRight, 1)] {
        // Alt+Left and Alt+Right are Back and Forward in the history, not tab keys.
        if ui.input(|i| i.key_pressed(key) && !i.modifiers.alt) {
            send(out, StackViewMsg::Step(by));
        }
    }
}
