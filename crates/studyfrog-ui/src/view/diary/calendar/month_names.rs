use super::*;
use crate::model::ui_language::{label, label_args};

/// The Fluent keys for month names, from January to December.
pub(in super::super) const MONTH_NAMES: [&str; 12] = [
    "diary-month-january",
    "diary-month-february",
    "diary-month-march",
    "diary-month-april",
    "diary-month-may",
    "diary-month-june",
    "diary-month-july",
    "diary-month-august",
    "diary-month-september",
    "diary-month-october",
    "diary-month-november",
    "diary-month-december",
];

/// The Fluent keys for weekday abbreviations, starting with Monday.
pub(in super::super) const WEEKDAY_NAMES: [&str; 7] = [
    "diary-weekday-mon",
    "diary-weekday-tue",
    "diary-weekday-wed",
    "diary-weekday-thu",
    "diary-weekday-fri",
    "diary-weekday-sat",
    "diary-weekday-sun",
];

/// Pushes a diary message onto the output.
pub(in super::super) fn diary_msg(out: &mut Vec<Msg>, m: DiaryMsg) {
    out.push(Msg::Diary(m));
}

/// Draw month calendar grid and the day entry pane.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    let lang = &state.lang;
    let selected = state.diary.selected_date;

    ui.horizontal(|ui| {
        let prev_glyph = "<";
        let prev = ui
            .button(prev_glyph)
            .on_hover_text(label(lang, "diary-cal-prev-hint"));
        let prev_a11y = label(lang, "diary-cal-prev-a11y");
        prev.widget_info(|| WidgetInfo::labeled(Role::Button, true, prev_a11y.as_ref()));
        if prev.clicked() {
            diary_msg(out, DiaryMsg::StepMonth(-1));
        }

        let m_idx = (selected.month.clamp(1, 12) - 1) as usize;
        let month_name = label(lang, MONTH_NAMES[m_idx]);
        let year_str = selected.year.to_string();
        let month_label = label_args(
            lang,
            "diary-month-year",
            &[("month", month_name.as_ref()), ("year", &year_str)],
        );
        ui.heading(month_label);

        let next_glyph = ">";
        let next = ui
            .button(next_glyph)
            .on_hover_text(label(lang, "diary-cal-next-hint"));
        let next_a11y = label(lang, "diary-cal-next-a11y");
        next.widget_info(|| WidgetInfo::labeled(Role::Button, true, next_a11y.as_ref()));
        if next.clicked() {
            diary_msg(out, DiaryMsg::StepMonth(1));
        }
    });

    ui.add_space(8.0);

    // Weekday headers
    ui.columns(7, |cols| {
        for (i, col) in cols.iter_mut().enumerate() {
            col.label(
                RichText::new(label(lang, WEEKDAY_NAMES[i]))
                    .strong()
                    .color(p.text_weak),
            );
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

                let date_str = format_date(cell_date);
                let count_str = day_entries.len().to_string();
                let a11y_name = label_args(
                    lang,
                    "diary-cal-day-a11y",
                    &[("date", &date_str), ("count", &count_str)],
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
                    .on_hover_text(label(lang, "diary-cal-day-hint"));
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
