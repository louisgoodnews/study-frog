//! The companion card: the frog with its mood, and the wardrobe of cosmetics to equip or see as locked.

use eframe::egui::{self, RichText};
use studyfrog_achieve::companion::{
    COSMETIC_CATALOG, companion_mood_label, companion_mood_line, evaluate_companion_mood,
    is_cosmetic_unlocked,
};

use crate::achievements::AchievementsMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::typo::{Tier, text};
use crate::view::games::{lang_text as lt, lang_text_args as lta};
use crate::view::{kit, navbar_logo};

/// Render the calm companion frog card and cosmetic wardrobe (`EPIC-081`).
pub fn draw_companion_card(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let lang = &state.lang;
    let mut show_companion = !state.app.companion_off;
    if ui
        .checkbox(&mut show_companion, lt(lang, "games-companion-show"))
        .on_hover_text(lt(lang, "games-companion-show-hint"))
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
                        lta(
                            lang,
                            "games-companion-heading",
                            &[("mood", companion_mood_label(mood))],
                        ),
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
                    lta(lang, "games-companion-equipped", &[("name", item.name)])
                } else if unlocked {
                    item.name.to_owned()
                } else {
                    lta(lang, "games-companion-locked", &[("name", item.name)])
                };
                let tip = if unlocked {
                    lta(lang, "games-companion-equip-item", &[("name", item.name)])
                } else {
                    lta(
                        lang,
                        "games-companion-unlock-hint",
                        &[("hint", item.unlock_hint)],
                    )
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
