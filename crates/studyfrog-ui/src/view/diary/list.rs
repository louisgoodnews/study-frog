//! List view of diary entries with stack and rating filters.
mod rest;
use rest::*;

use crate::msg::MsgBrowse;

use eframe::egui::{self, RichText, Role, TextEdit, WidgetInfo};
use studyfrog_core::civil::format_date;
use studyfrog_core::diary::STANDARD_SCALES;

use crate::diary_filter::filter_entries;
use crate::diary_msg::DiaryMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::{home_hero, redesign_parts};

/// Pushes a diary message onto the output.
fn diary_msg(out: &mut Vec<Msg>, m: DiaryMsg) {
    out.push(Msg::Diary(m));
}

/// Draw the filtered list of diary entries.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);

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
            ui.label(RichText::new("No diary entries match the filter.").color(p.text_weak));
            ui.add_space(8.0);
            let clear_btn = ui
                .button("Clear filters")
                .on_hover_text("Removes every filter.");
            clear_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Clear filters"));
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
                                    format!("Open {} in Markdown editor", entry.title),
                                )
                            });
                            if open_btn.clicked() {
                                out.push(Msg::Browse(MsgBrowse::OpenItem(entry.uid)));
                            }

                            let edit_btn =
                                ui.button("Edit").on_hover_text("Opens this for editing.");
                            edit_btn.widget_info(|| {
                                WidgetInfo::labeled(
                                    Role::Button,
                                    true,
                                    format!("Edit {}", entry.title),
                                )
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
