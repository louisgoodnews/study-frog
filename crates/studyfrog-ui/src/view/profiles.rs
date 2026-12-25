//! Overhauled profile switcher and manager (STORY-0138): avatar badge, clean card layouts, safe delete flow.

use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, RichText};
use studyfrog_config::profiles::DEFAULT_PROFILE;

use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::profile_ui::ProfileMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::home_hero;
use crate::view::kit;
use crate::view::widgets::text_field;

/// Pushes a profile message onto the output.
fn send(out: &mut Vec<Msg>, m: ProfileMsg) {
    out.push(Msg::Profile(m));
}

/// Draws a small rounded badge with the first letter of the profile name.
fn avatar_badge(ui: &mut egui::Ui, name: &str, bg: Color32, fg: Color32) {
    let initial = name
        .chars()
        .next()
        .unwrap_or('?')
        .to_uppercase()
        .to_string();
    Frame::new()
        .fill(bg)
        .corner_radius(CornerRadius::same(12))
        .inner_margin(Margin::symmetric(8, 4))
        .show(ui, |ui| {
            ui.label(RichText::new(initial).color(fg).strong());
        });
}

/// The profiles of this install.
pub(super) fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = &state.profiles;
    let (lang, pal) = (&state.lang, palette_of(ui));
    let l = |k| label(lang, k);
    let la = label_args;

    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            avatar_badge(ui, &p.list.current, pal.accent, pal.on_accent);
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let args = [("name", p.list.current.as_str())];
                    let cur = la(lang, "ui-modals-profiles-current", &args);
                    ui.label(RichText::new(cur).strong());
                    kit::pill(ui, &l("ui-modals-profiles-active"), pal.accent);
                });
                ui.weak(l("ui-modals-profiles-workspace"));
            });
        });
    });

    let others: Vec<_> = p
        .list
        .names
        .iter()
        .filter(|n| **n != p.list.current)
        .collect();
    if !others.is_empty() {
        ui.add_space(4.0);
        ui.weak(l("ui-modals-profiles-switch-heading"));
        for name in others {
            home_hero::card(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    avatar_badge(ui, name, pal.surface_hover, pal.text);
                    let sw = la(lang, "ui-modals-profiles-switch-to", &[("name", name)]);
                    let btn_sz = egui::vec2(120.0, 24.0);
                    if ui
                        .add(egui::Button::new(RichText::new(sw).strong()).min_size(btn_sz))
                        .on_hover_text(l("ui-modals-profiles-switch-hint"))
                        .clicked()
                    {
                        send(out, ProfileMsg::Switch(name.clone()));
                    }
                    if *name != DEFAULT_PROFILE {
                        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                            if p.confirm_delete.as_deref() == Some(name.as_str()) {
                                if ui
                                    .small_button(l("ui-modals-profiles-keep"))
                                    .on_hover_text(l("ui-modals-profiles-keep-hint"))
                                    .clicked()
                                {
                                    send(out, ProfileMsg::CancelDelete);
                                }
                                let args = [("name", name.as_str())];
                                let rdel = la(lang, "ui-modals-profiles-really-delete", &args);
                                if ui
                                    .button(RichText::new(rdel).color(pal.danger))
                                    .on_hover_text(l("ui-modals-profiles-really-delete-hint"))
                                    .clicked()
                                {
                                    send(out, ProfileMsg::ConfirmDelete);
                                }
                            } else {
                                let del = la(lang, "ui-modals-profiles-delete", &[("name", name)]);
                                let del_h = l("ui-modals-profiles-delete-hint");
                                if ui.small_button(del).on_hover_text(del_h).clicked() {
                                    send(out, ProfileMsg::AskDelete(name.clone()));
                                }
                            }
                        });
                    }
                });
            });
            ui.add_space(2.0);
        }
    }

    if p.confirm_delete.is_some() {
        ui.add_space(2.0);
        let note = RichText::new(l("ui-modals-profiles-delete-note"))
            .small()
            .color(pal.text_weak);
        ui.label(note);
    }

    ui.add_space(6.0);
    home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(l("ui-modals-profiles-add-heading")).strong());
        ui.add_space(2.0);
        let hint = l("ui-modals-profiles-new-hint");
        if let Some(t) = text_field(ui, &l("ui-modals-profiles-new-label"), &p.draft, &hint, 1) {
            send(out, ProfileMsg::Draft(t));
        }
        ui.add_space(4.0);
        let txt = RichText::new(l("ui-modals-profiles-create")).strong();
        let sz = egui::vec2(ui.available_width(), 26.0);
        if ui
            .add(egui::Button::new(txt).fill(pal.accent).min_size(sz))
            .on_hover_text(l("ui-modals-profiles-create-hint"))
            .clicked()
        {
            send(out, ProfileMsg::Create);
        }
    });
}
