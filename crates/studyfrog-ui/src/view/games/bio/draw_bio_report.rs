use super::*;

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
