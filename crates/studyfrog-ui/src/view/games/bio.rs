//! Bio check-in prompt (`STORY-0253`) and Reports > Bio view (`EPIC-078`).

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

/// Draw the Reports > Bio tab (`EPIC-078`).
pub fn draw_bio_report(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if !state.bio.loaded {
        send(out, BioMsg::Load);
    }
    let p = palette_of(ui);
    ui.add_space(6.0);
    crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
        crate::view::home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(text(ui, "Quick log", Tier::Heading).strong());
            ui.horizontal_wrapped(|ui| {
                for (kind, label, dur) in [
                    (BioKind::Eat, "Ate (just now)", None),
                    (BioKind::Drink, "Drank (just now)", None),
                    (BioKind::Sleep, "Slept 7h (last night)", Some(420)),
                ] {
                    if kit::quiet_button(ui, label)
                        .on_hover_text(format!("Records a {} event.", bio_kind_label(kind)))
                        .clicked()
                    {
                        send(
                            out,
                            BioMsg::LogQuick {
                                kind,
                                ago_minutes: 0,
                                duration_min: dur,
                                label: Some(label.to_owned()),
                            },
                        );
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label("Check-in timing:");
                for (timing, label) in [
                    (BioPromptTiming::Off, "Off"),
                    (BioPromptTiming::MidRun, "Mid-run"),
                    (BioPromptTiming::PostRun, "Post-run"),
                    (BioPromptTiming::Both, "Both"),
                ] {
                    if ui
                        .selectable_label(state.bio.timing == timing, label)
                        .on_hover_text("Chooses when rehearsal prompts for bio check-ins.")
                        .clicked()
                    {
                        send(out, BioMsg::SetTiming(timing));
                    }
                }
            });
        });
        ui.add_space(8.0);

        let Some(snap) = &state.bio.snapshot else {
            ui.label("Loading bio summary…");
            return;
        };

        crate::view::home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(text(ui, "Last 24 hours & recall correlation", Tier::Heading).strong());
            ui.label(format!(
                "Meals: {}   |   Drinks: {}   |   Sleep: {} min   |   Total logged: {}",
                snap.summary.eat_count_24h,
                snap.summary.drink_count_24h,
                snap.summary.sleep_minutes_24h,
                snap.summary.total_events
            ));
            let fmt_acc = |acc: Option<f64>, n: usize| -> String {
                match acc {
                    Some(a) => format!("{:.0}% ({n})", a * 100.0),
                    None => "no data".to_owned(),
                }
            };
            ui.label(
                RichText::new(format!(
                    "Hydrated (<3h) recall: {} vs. other: {}  |  Fed (<5h): {} vs. other: {}",
                    fmt_acc(
                        snap.correlation.hydrated_accuracy,
                        snap.correlation.hydrated_count
                    ),
                    fmt_acc(
                        snap.correlation.dehydrated_accuracy,
                        snap.correlation.dehydrated_count
                    ),
                    fmt_acc(snap.correlation.fed_accuracy, snap.correlation.fed_count),
                    fmt_acc(
                        snap.correlation.unfed_accuracy,
                        snap.correlation.unfed_count
                    ),
                ))
                .color(p.text_weak),
            );
        });
        ui.add_space(8.0);

        crate::view::home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(text(ui, "Recent bio timeline", Tier::Heading).strong());
            if snap.events.is_empty() {
                ui.weak("No bio events logged yet.");
            } else {
                for ev in snap.events.iter().take(20) {
                    ui.horizontal(|ui| {
                        let desc = ev.label.as_deref().unwrap_or(bio_kind_label(ev.kind));
                        ui.label(format!("{} - {}", bio_kind_label(ev.kind), desc));
                        if let Some(amt) = &ev.amount {
                            ui.weak(amt);
                        }
                        if kit::quiet_button(ui, "Delete")
                            .on_hover_text("Deletes this bio event.")
                            .clicked()
                        {
                            send(out, BioMsg::Delete(bio_uid_string(ev)));
                        }
                    });
                }
            }
        });
    });
}
