use super::*;
use crate::view::games::{lang_text as lt, lang_text_args as lta};

/// Draw the Reports > Bio tab (`EPIC-078`).
pub fn draw_bio_report(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if !state.bio.loaded {
        send(out, BioMsg::Load);
    }
    let p = palette_of(ui);
    let lang = &state.lang;
    ui.add_space(6.0);
    crate::view::kit_card::spanning_frame(ui, egui::Frame::new(), |ui| {
        crate::view::home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(text(ui, lt(lang, "games-bio-quick-log"), Tier::Heading).strong());
            ui.horizontal_wrapped(|ui| {
                for (kind, key, dur) in [
                    (BioKind::Eat, "games-bio-ate-now", None),
                    (BioKind::Drink, "games-bio-drank-now", None),
                    (BioKind::Sleep, "games-bio-slept-7h", Some(420)),
                ] {
                    let lbl = lt(lang, key);
                    let tip = lta(
                        lang,
                        "games-bio-record-hint",
                        &[("kind", bio_kind_label(kind))],
                    );
                    if kit::quiet_button(ui, &lbl).on_hover_text(tip).clicked() {
                        send(
                            out,
                            BioMsg::LogQuick {
                                kind,
                                ago_minutes: 0,
                                duration_min: dur,
                                label: Some(lbl),
                            },
                        );
                    }
                }
            });
            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(lt(lang, "games-bio-timing-label"));
                let tip = lt(lang, "games-bio-timing-hint");
                for (timing, key) in [
                    (BioPromptTiming::Off, "games-bio-timing-off"),
                    (BioPromptTiming::MidRun, "games-bio-timing-mid"),
                    (BioPromptTiming::PostRun, "games-bio-timing-post"),
                    (BioPromptTiming::Both, "games-bio-timing-both"),
                ] {
                    if ui
                        .selectable_label(state.bio.timing == timing, lt(lang, key))
                        .on_hover_text(&tip)
                        .clicked()
                    {
                        send(out, BioMsg::SetTiming(timing));
                    }
                }
            });
        });
        ui.add_space(8.0);

        let Some(snap) = &state.bio.snapshot else {
            ui.label(lt(lang, "games-bio-loading"));
            return;
        };

        crate::view::home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(text(ui, lt(lang, "games-bio-24h-heading"), Tier::Heading).strong());
            let meals = snap.summary.eat_count_24h.to_string();
            let drinks = snap.summary.drink_count_24h.to_string();
            let sleep = snap.summary.sleep_minutes_24h.to_string();
            let total = snap.summary.total_events.to_string();
            ui.label(lta(
                lang,
                "games-bio-summary-line",
                &[
                    ("meals", &meals),
                    ("drinks", &drinks),
                    ("sleep", &sleep),
                    ("total", &total),
                ],
            ));
            let no_data = lt(lang, "games-bio-no-data");
            let fmt_acc = |acc: Option<f64>, n: usize| -> String {
                match acc {
                    Some(a) => format!("{:.0}% ({n})", a * 100.0),
                    None => no_data.clone(),
                }
            };
            let h_acc = fmt_acc(
                snap.correlation.hydrated_accuracy,
                snap.correlation.hydrated_count,
            );
            let d_acc = fmt_acc(
                snap.correlation.dehydrated_accuracy,
                snap.correlation.dehydrated_count,
            );
            let f_acc = fmt_acc(snap.correlation.fed_accuracy, snap.correlation.fed_count);
            let u_acc = fmt_acc(
                snap.correlation.unfed_accuracy,
                snap.correlation.unfed_count,
            );
            ui.label(
                RichText::new(lta(
                    lang,
                    "games-bio-corr-line",
                    &[
                        ("hydrated", &h_acc),
                        ("dehydrated", &d_acc),
                        ("fed", &f_acc),
                        ("unfed", &u_acc),
                    ],
                ))
                .color(p.text_weak),
            );
        });
        ui.add_space(8.0);

        crate::view::home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(text(ui, lt(lang, "games-bio-timeline-heading"), Tier::Heading).strong());
            if snap.events.is_empty() {
                ui.weak(lt(lang, "games-bio-empty"));
            } else {
                let del_lbl = lt(lang, "games-bio-delete");
                let del_tip = lt(lang, "games-bio-delete-hint");
                for ev in snap.events.iter().take(20) {
                    ui.horizontal(|ui| {
                        let desc = ev.label.as_deref().unwrap_or(bio_kind_label(ev.kind));
                        ui.label(format!("{} - {}", bio_kind_label(ev.kind), desc));
                        if let Some(amt) = &ev.amount {
                            ui.weak(amt);
                        }
                        if kit::quiet_button(ui, &del_lbl)
                            .on_hover_text(&del_tip)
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
