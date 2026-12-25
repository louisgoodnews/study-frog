//! Calm StudyFrog companion wardrobe (`EPIC-081`) and post-run achievement unlock reveal (`STORY-0255`).

use eframe::egui::{self, RichText, Stroke};
use studyfrog_achieve::companion::CompanionMood;

use crate::achievements::AchievementsMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::typo::Tier;
use crate::view::games::{lang_text as lt, lang_text_args as lta};
use crate::view::{kit, navbar_logo};

mod card;
pub use card::draw_companion_card;

/// Render the celebratory achievement-unlocked reveal banner (`STORY-0255`).
///
/// Never rendered during active retrieval (`zen_in_runs`); honors `reduced_motion`.
pub fn draw_unlock_reveal(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(reveal) = &state.unlock_queue.active else {
        return;
    };
    let p = palette_of(ui);
    let lang = &state.lang;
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
                    RichText::new(lta(
                        lang,
                        "games-companion-unlocked",
                        &[("title", &reveal.title)],
                    ))
                    .size(crate::typo::size(ui, Tier::Heading))
                    .color(p.accent)
                    .strong(),
                );
                ui.label(RichText::new(&reveal.detail).color(p.text_weak));
                if let (Some(cid), Some(cname)) = (reveal.cosmetic_id, reveal.cosmetic_name) {
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(lta(lang, "games-companion-reward", &[("name", cname)]))
                                .color(p.success),
                        );
                        if kit::quiet_button(ui, &lt(lang, "games-companion-equip"))
                            .on_hover_text(lt(lang, "games-companion-equip-hint"))
                            .clicked()
                        {
                            out.push(Msg::Achievements(AchievementsMsg::EquipSkin(Some(
                                cid.to_owned(),
                            ))));
                        }
                    });
                }
            });
            ui.with_layout(crate::view::mirror::end(ui, egui::Align::TOP), |ui| {
                if kit::quiet_button(ui, &lt(lang, "games-companion-dismiss"))
                    .on_hover_text(lt(lang, "games-companion-dismiss-hint"))
                    .clicked()
                {
                    out.push(Msg::Achievements(AchievementsMsg::DismissUnlock));
                }
            });
        });
    });
    ui.add_space(8.0);
}
