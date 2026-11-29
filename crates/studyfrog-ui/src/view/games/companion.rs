//! Calm StudyFrog companion wardrobe (`EPIC-081`) and post-run achievement unlock reveal (`STORY-0255`).

use eframe::egui::{self, RichText, Stroke};
use studyfrog_achieve::companion::{
    COSMETIC_CATALOG, CompanionMood, companion_mood_label, companion_mood_line,
    evaluate_companion_mood, is_cosmetic_unlocked,
};

use crate::achievements::AchievementsMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::typo::{Tier, text};
use crate::view::{kit, navbar_logo};

/// Render the celebratory achievement-unlocked reveal banner (`STORY-0255`).
///
/// Never rendered during active retrieval (`zen_in_runs`); honors `reduced_motion`.
pub fn draw_unlock_reveal(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(reveal) = &state.unlock_queue.active else {
        return;
    };
    let p = palette_of(ui);
    let static_mode = state.app.appearance.reduced_motion;
    let frame = egui::Frame::new()
        .fill(p.surface)
        .stroke(Stroke::new(if static_mode { 1.0 } else { 1.5 }, p.accent))
        .corner_radius(8.0)
        .inner_margin(egui::Margin::same(12));

    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            navbar_logo::frog_with_skin(
                ui,
                reveal.cosmetic_id.or(state.app.companion_skin.as_deref()),
                CompanionMood::Milestone,
                32.0,
            );
            ui.add_space(8.0);
            ui.vertical(|ui| {
                ui.label(
                    RichText::new(format!("Achievement unlocked: {}", reveal.title))
                        .size(crate::typo::size(ui, Tier::Heading))
                        .color(p.accent)
                        .strong(),
                );
                ui.label(RichText::new(&reveal.detail).color(p.text_weak));
                if let (Some(cid), Some(cname)) = (reveal.cosmetic_id, reveal.cosmetic_name) {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(format!("Unlocked companion reward: {cname}"))
                                .color(p.success),
                        );
                        if kit::quiet_button(ui, "Equip")
                            .on_hover_text("Equips this companion reward right away.")
                            .clicked()
                        {
                            out.push(Msg::Achievements(AchievementsMsg::EquipSkin(Some(
                                cid.to_owned(),
                            ))));
                        }
                    });
                }
            });
            ui.with_layout(egui::Layout::right_to_left(egui::Align::TOP), |ui| {
                if kit::quiet_button(ui, "Dismiss")
                    .on_hover_text(
                        "Closes this reveal and shows the next unlocked achievement, if any.",
                    )
                    .clicked()
                {
                    out.push(Msg::Achievements(AchievementsMsg::DismissUnlock));
                }
            });
        });
    });
    ui.add_space(8.0);
}

/// Render the calm companion frog card and cosmetic wardrobe (`EPIC-081`).
pub fn draw_companion_card(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let mut show_companion = !state.app.companion_off;
    if ui
        .checkbox(&mut show_companion, "Show companion frog")
        .on_hover_text("Shows or hides your non-punitive StudyFrog companion.")
        .changed()
    {
        out.push(Msg::Achievements(AchievementsMsg::ToggleCompanion(
            show_companion,
        )));
    }
    if !show_companion {
        return;
    }

    let unlocked_rules: Vec<&str> = state
        .achievements
        .as_ref()
        .map(|r| {
            r.entries
                .iter()
                .filter(|e| e.unlocked.is_some())
                .map(|e| e.rule.as_str())
                .collect()
        })
        .unwrap_or_default();
    let newly = state.achievements.as_ref().map_or(0, |r| r.new.len());
    let streak = state.home.as_ref().map_or(0, |h| h.streak_days);
    let mood = evaluate_companion_mood(streak, 0, newly, None);

    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            navbar_logo::frog_with_skin(ui, state.app.companion_skin.as_deref(), mood, 40.0);
            ui.add_space(10.0);
            ui.vertical(|ui| {
                ui.label(
                    text(
                        ui,
                        format!("StudyFrog Companion ({})", companion_mood_label(mood)),
                        Tier::Heading,
                    )
                    .strong(),
                );
                ui.label(RichText::new(companion_mood_line(mood)).color(p.text_weak));
            });
        });
        ui.add_space(8.0);
        ui.horizontal_wrapped(|ui| {
            for item in COSMETIC_CATALOG {
                let unlocked = is_cosmetic_unlocked(item.id, &unlocked_rules);
                let equipped = state.app.companion_skin.as_deref() == Some(item.id)
                    || (state.app.companion_skin.is_none() && item.id == "classic-frog");
                let label = if equipped {
                    format!("{} (Equipped)", item.name)
                } else if unlocked {
                    item.name.to_owned()
                } else {
                    format!("{} (Locked)", item.name)
                };
                let tip = if unlocked {
                    format!("Equip {}", item.name)
                } else {
                    format!("Unlock: {}", item.unlock_hint)
                };
                if ui
                    .add_enabled(unlocked, egui::Button::new(label))
                    .on_hover_text(tip)
                    .clicked()
                {
                    out.push(Msg::Achievements(AchievementsMsg::EquipSkin(Some(
                        item.id.to_owned(),
                    ))));
                }
            }
        });
    });
    ui.add_space(8.0);
}
