use super::*;

/// Draws the pane for one day: its heading, a button to write an entry for the day, and the entries recorded on it.
pub(in crate::view::diary::calendar) fn day_entries_pane(
    state: &State,
    date: Date,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let p = palette_of(ui);
    let day_entries = entries_for_date(&state.diary.entries, date);

    ui.horizontal(|ui| {
        ui.heading(format!("Entries for {}", format_date(date)));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let new_btn = crate::view::kit::primary_button(ui, "+ Write entry for this day")
                .on_hover_text("Starts a diary entry for this day.");
            new_btn.widget_info(|| {
                WidgetInfo::labeled(
                    Role::Button,
                    true,
                    format!("Write entry for {}", format_date(date)),
                )
            });
            if new_btn.clicked() {
                diary_msg(out, DiaryMsg::NewEntry(date));
            }
        });
    });

    ui.add_space(8.0);

    if day_entries.is_empty() {
        ui.weak(format!(
            "No diary entries recorded for {}.",
            format_date(date)
        ));
        return;
    }

    for entry in day_entries {
        home_hero::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(&entry.title);
                if let Some(mins) = entry.study_minutes {
                    redesign_parts::badge(ui, &format!("{mins} min"));
                }
                for s in &entry.stacks {
                    redesign_parts::badge(ui, s);
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let open_btn = ui
                        .button("Open in Editor")
                        .on_hover_text("Opens this in the Markdown editor.");
                    open_btn.widget_info(|| {
                        WidgetInfo::labeled(
                            Role::Button,
                            true,
                            format!("Open {} in Editor", entry.title),
                        )
                    });
                    if open_btn.clicked() {
                        out.push(Msg::Browse(MsgBrowse::OpenItem(entry.uid)));
                    }

                    let edit_btn = ui.button("Edit").on_hover_text("Opens this for editing.");
                    edit_btn.widget_info(|| {
                        WidgetInfo::labeled(Role::Button, true, format!("Edit {}", entry.title))
                    });
                    if edit_btn.clicked() {
                        diary_msg(out, DiaryMsg::EditEntry(entry.uid));
                    }
                });
            });

            if !entry.ratings.is_empty() {
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for (k, v) in &entry.ratings {
                        let text = match v {
                            studyfrog_core::diary::RatingValue::Int(n) => format!("{k}: {n}/5"),
                            studyfrog_core::diary::RatingValue::Text(t) => format!("{k}: {t}"),
                        };
                        redesign_parts::badge(ui, &text);
                    }
                });
            }

            if !entry.content.trim().is_empty() {
                ui.add_space(4.0);
                let preview: String = entry.content.lines().take(3).collect::<Vec<_>>().join(" ");
                ui.label(RichText::new(preview).italics().color(p.text_weak));
            }
        });
        ui.add_space(6.0);
    }
}
