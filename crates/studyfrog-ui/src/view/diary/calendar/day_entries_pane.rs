use super::*;
use crate::model::ui_language::{label, label_args};

/// Draws the pane for one day: its heading, a button to write an entry for the day, and the entries recorded on it.
pub(in super::super) fn day_entries_pane(
    state: &State,
    date: Date,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let p = palette_of(ui);
    let lang = &state.lang;
    let date_str = format_date(date);
    let day_entries = entries_for_date(&state.diary.entries, date);

    ui.horizontal(|ui| {
        ui.heading(label_args(
            lang,
            "diary-day-entries-heading",
            &[("date", &date_str)],
        ));
        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            let new_btn =
                crate::view::kit::primary_button(ui, label(lang, "diary-day-write-btn").as_ref())
                    .on_hover_text(label(lang, "diary-day-write-hint"));
            let write_a11y = label_args(lang, "diary-day-write-a11y", &[("date", &date_str)]);
            new_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, &write_a11y));
            if new_btn.clicked() {
                diary_msg(out, DiaryMsg::NewEntry(date));
            }
        });
    });

    ui.add_space(8.0);

    if day_entries.is_empty() {
        ui.weak(label_args(
            lang,
            "diary-day-entries-empty",
            &[("date", &date_str)],
        ));
        return;
    }

    for entry in day_entries {
        home_hero::card(ui, |ui| {
            ui.horizontal(|ui| {
                ui.strong(&entry.title);
                if let Some(mins) = entry.study_minutes {
                    let mins_str = mins.to_string();
                    redesign_parts::badge(
                        ui,
                        &label_args(lang, "diary-minutes-badge", &[("minutes", &mins_str)]),
                    );
                }
                for s in &entry.stacks {
                    redesign_parts::badge(ui, s);
                }
                ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                    let open_btn = ui
                        .button(label(lang, "diary-open-in-editor"))
                        .on_hover_text(label(lang, "diary-open-in-editor-hint"));
                    let open_a11y = label_args(
                        lang,
                        "diary-open-in-editor-a11y",
                        &[("title", &entry.title)],
                    );
                    open_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, &open_a11y));
                    if open_btn.clicked() {
                        out.push(Msg::Browse(MsgBrowse::OpenItem(entry.uid)));
                    }

                    let edit_btn = ui
                        .button(label(lang, "diary-edit"))
                        .on_hover_text(label(lang, "diary-edit-hint"));
                    let edit_a11y = label_args(lang, "diary-edit-a11y", &[("title", &entry.title)]);
                    edit_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, &edit_a11y));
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
