//! Month calendar view of diary entries.
mod rest;
use rest::*;

use crate::msg::MsgBrowse;

use eframe::egui::{self, RichText, Role, WidgetInfo, vec2};
use studyfrog_core::civil::{Date, Weekday, format_date, month_grid};

use crate::diary_filter::entries_for_date;
use crate::diary_msg::DiaryMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::{home_hero, redesign_parts};

/// The English month names, from January to December.
const MONTH_NAMES: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
/// The weekday abbreviations, starting with Monday.
const WEEKDAY_NAMES: [&str; 7] = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];

/// Pushes a diary message onto the output.
fn diary_msg(out: &mut Vec<Msg>, m: DiaryMsg) {
    out.push(Msg::Diary(m));
}

/// Draw month calendar grid and the day entry pane.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let selected = state.diary.selected_date;

    ui.horizontal(|ui| {
        let prev = ui
            .button("<")
            .on_hover_text("Goes to the month before this one.");
        prev.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Previous month"));
        if prev.clicked() {
            diary_msg(out, DiaryMsg::StepMonth(-1));
        }

        let m_idx = (selected.month.clamp(1, 12) - 1) as usize;
        let month_label = format!("{} {}", MONTH_NAMES[m_idx], selected.year);
        ui.heading(month_label);

        let next = ui
            .button(">")
            .on_hover_text("Goes to the month after this one.");
        next.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Next month"));
        if next.clicked() {
            diary_msg(out, DiaryMsg::StepMonth(1));
        }
    });

    ui.add_space(8.0);

    // Weekday headers
    ui.columns(7, |cols| {
        for (i, col) in cols.iter_mut().enumerate() {
            col.label(RichText::new(WEEKDAY_NAMES[i]).strong().color(p.text_weak));
        }
    });

    ui.add_space(4.0);

    // 42-day calendar grid
    let grid = month_grid(selected.year, selected.month, Weekday::Mon);
    for week in 0..6 {
        ui.columns(7, |cols| {
            for day_idx in 0..7 {
                let cell_date = grid[week * 7 + day_idx];
                let is_current_month = cell_date.month == selected.month;
                let is_selected = cell_date == selected;
                let day_entries = entries_for_date(&state.diary.entries, cell_date);
                let col = &mut cols[day_idx];

                let mut btn_text = format!("{}", cell_date.day);
                if !day_entries.is_empty() {
                    btn_text.push_str(&format!(" ({})", day_entries.len()));
                }

                let rich = if is_selected {
                    RichText::new(btn_text).strong().color(p.background)
                } else if is_current_month {
                    RichText::new(btn_text).color(p.text)
                } else {
                    RichText::new(btn_text).color(p.text_weak)
                };

                let a11y_name = format!(
                    "Select date {} with {} entries",
                    format_date(cell_date),
                    day_entries.len()
                );

                let resp = col
                    .add(
                        if is_selected {
                            egui::Button::new(rich).fill(p.accent)
                        } else if !day_entries.is_empty() {
                            egui::Button::new(rich).fill(p.surface)
                        } else {
                            egui::Button::new(rich)
                        }
                        .min_size(vec2(col.available_width(), 28.0)),
                    )
                    .on_hover_text("Opens this day, to read or write its diary entry.");
                resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, &a11y_name));
                if resp.clicked() {
                    diary_msg(out, DiaryMsg::SelectDate(cell_date));
                }
            }
        });
        ui.add_space(2.0);
    }

    ui.add_space(16.0);
    day_entries_pane(state, selected, ui, out);
}
