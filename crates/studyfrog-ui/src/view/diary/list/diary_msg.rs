use super::*;
use crate::model::ui_language::{label, label_args};

/// Pushes a diary message onto the output.
pub(in super::super) fn diary_msg(out: &mut Vec<Msg>, m: DiaryMsg) {
    out.push(Msg::Diary(m));
}

/// Draw the filtered list of diary entries.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let lang = &state.lang;

    filter_controls(state, ui, out);
    ui.add_space(12.0);

    let filtered = filter_entries(
        &state.diary.entries,
        &state.diary.search_query,
        state.diary.filter_stack.as_deref(),
        state.diary.filter_rating_scale.as_deref(),
        state.diary.filter_min_rating,
    );

    if filtered.is_empty() {
        ui.add_space(20.0);
        home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(label(lang, "diary-list-empty")).color(p.text_weak));
            ui.add_space(8.0);
            let clear_label = label(lang, "diary-clear-filters");
            let clear_btn = ui
                .button(clear_label.as_ref())
                .on_hover_text(label(lang, "diary-clear-filters-hint"));
            clear_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, clear_label.as_ref()));
            if clear_btn.clicked() {
                diary_msg(out, DiaryMsg::SetSearch(String::new()));
                diary_msg(out, DiaryMsg::SetFilterStack(None));
                diary_msg(out, DiaryMsg::SetFilterRating(None, None));
            }
        });
        return;
    }

    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for entry in filtered {
                home_hero::card(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.horizontal(|ui| {
                        ui.heading(&entry.title);
                        ui.label(
                            RichText::new(format_date(entry.date))
                                .strong()
                                .color(p.accent),
                        );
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
                                "diary-list-open-a11y",
                                &[("title", &entry.title)],
                            );
                            open_btn.widget_info(|| {
                                WidgetInfo::labeled(Role::Button, true, &open_a11y)
                            });
                            if open_btn.clicked() {
                                out.push(Msg::Browse(MsgBrowse::OpenItem(entry.uid)));
                            }

                            let edit_btn = ui
                                .button(label(lang, "diary-edit"))
                                .on_hover_text(label(lang, "diary-edit-hint"));
                            let edit_a11y =
                                label_args(lang, "diary-edit-a11y", &[("title", &entry.title)]);
                            edit_btn.widget_info(|| {
                                WidgetInfo::labeled(Role::Button, true, &edit_a11y)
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
                                    studyfrog_core::diary::RatingValue::Int(n) => {
                                        format!("{k}: {n}/5")
                                    }
                                    studyfrog_core::diary::RatingValue::Text(t) => {
                                        format!("{k}: {t}")
                                    }
                                };
                                redesign_parts::badge(ui, &text);
                            }
                        });
                    }

                    if !entry.content.trim().is_empty() {
                        ui.add_space(4.0);
                        let preview: String =
                            entry.content.lines().take(2).collect::<Vec<_>>().join(" ");
                        ui.label(RichText::new(preview).italics().color(p.text_weak));
                    }
                });
                ui.add_space(8.0);
            }
        });
}
