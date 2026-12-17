//! Bio check-in prompt (`STORY-0253`) and Reports > Bio view (`EPIC-078`).
mod rest;
pub use rest::*;

use eframe::egui::{self, RichText};
use studyfrog_core::bio::{BioKind, BioPromptTiming, bio_kind_label};
use studyfrog_report::bio::should_prompt_kind;
use studyfrog_service::bio::bio_uid_string;

use crate::msg::Msg;
use crate::setup::bio::BioMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::typo::{Tier, text};
use crate::view::kit;

/// Pushes a bio message onto the output.
fn send(out: &mut Vec<Msg>, m: BioMsg) {
    out.push(Msg::Bio(m));
}

/// Draw the non-blocking mid-run / post-run bio check-in card (`STORY-0253`).
pub fn draw_bio_checkin(state: &State, is_mid_run: bool, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if state.bio.dismissed {
        return;
    }
    let allowed = match state.bio.timing {
        BioPromptTiming::Off => false,
        BioPromptTiming::MidRun => is_mid_run,
        BioPromptTiming::PostRun => !is_mid_run,
        BioPromptTiming::Both => true,
    };
    if !allowed {
        return;
    }
    let p = palette_of(ui);
    let now_ms = state.home.as_ref().map_or(0, |h| h.now_ms);
    let events = state
        .bio
        .snapshot
        .as_ref()
        .map(|s| s.events.as_slice())
        .unwrap_or(&[]);
    let need_drink =
        now_ms == 0 || should_prompt_kind(events, BioKind::Drink, now_ms, 2 * 3_600_000);
    let need_eat = now_ms == 0 || should_prompt_kind(events, BioKind::Eat, now_ms, 4 * 3_600_000);
    let need_sleep =
        now_ms == 0 || should_prompt_kind(events, BioKind::Sleep, now_ms, 12 * 3_600_000);
    if !need_drink && !need_eat && !need_sleep {
        return;
    }

    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(text(ui, "Quick bio check-in", Tier::Heading).strong());
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if kit::quiet_button(ui, "Skip")
                    .on_hover_text("Dismisses this bio check-in for the current session.")
                    .clicked()
                {
                    send(out, BioMsg::DismissPrompt);
                }
            });
        });
        ui.label(
            RichText::new(
                "Optional: log when you last ate, drank, or slept so Reports can track patterns.",
            )
            .color(p.text_weak),
        );
        ui.add_space(4.0);
        if need_drink {
            quick_row("Drank", BioKind::Drink, None, ui, out);
        }
        if need_eat {
            quick_row("Ate", BioKind::Eat, None, ui, out);
        }
        if need_sleep {
            quick_row("Slept 7h", BioKind::Sleep, Some(420), ui, out);
        }
    });
    ui.add_space(6.0);
}

/// Draws a row of quick-log buttons for one kind of entry, each logging it as happening just now, 30 minutes, an hour or two hours ago.
fn quick_row(
    prefix: &str,
    kind: BioKind,
    duration_min: Option<u32>,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal_wrapped(|ui| {
        ui.label(prefix);
        for (ago, chip) in [
            (0, "Just now"),
            (30, "30m ago"),
            (60, "1h ago"),
            (120, "2h+ ago"),
        ] {
            if kit::quiet_button(ui, &format!("{prefix}: {chip}"))
                .on_hover_text(format!("Logs {prefix} ({chip})."))
                .clicked()
            {
                send(
                    out,
                    BioMsg::LogQuick {
                        kind,
                        ago_minutes: ago,
                        duration_min,
                        label: Some(prefix.to_owned()),
                    },
                );
            }
        }
    });
}
