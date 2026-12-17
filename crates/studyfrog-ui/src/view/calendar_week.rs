//! Calendar 7-day weekly schedule view (STORY-0142).
mod rest;
use rest::*;

use eframe::egui::{self, RichText, Role, Sense, WidgetInfo, vec2};

use crate::view::homework_marks;
use studyfrog_calendar::recurrence::occurrences_all;
use studyfrog_calendar::session::{Occurrence, Session, event_kind_name};
use studyfrog_core::civil::{Date, add_days, format_date, format_minute, weekday, weekday_index};
use studyfrog_core::uid::Uid;

use crate::msg::Msg;
use crate::plan_msg::PlanMsg;
use crate::state::State;
use crate::theme::palette_of;
use crate::view::calendar_grid::kind_color;
use crate::view::{home_hero, kit};

/// The first hour shown in the week grid.
const START_HOUR: u16 = 6;
/// The hour at which the week grid ends.
const END_HOUR: u16 = 22;
/// The height of one hour row of the week grid, in points.
const ROW_HEIGHT: f32 = 42.0;
/// The width of the time column at the left of the week grid, in points.
const TIME_COL_WIDTH: f32 = 50.0;
/// The room the vertical scroll bar takes at the right edge of the hourly grid.
const SCROLL_BAR_ROOM: f32 = 16.0;

/// Returns the seven days, starting from Monday, of the week that contains the selected day.
fn week_days(selected: Date) -> [Date; 7] {
    let offset = i64::from(weekday_index(weekday(selected)));
    let monday = add_days(selected, -offset);
    std::array::from_fn(|i| add_days(monday, i as i64))
}

/// Returns the three-letter name of a weekday index, where Monday is zero.
fn weekday_name(idx: usize) -> &'static str {
    match idx {
        0 => "Mon",
        1 => "Tue",
        2 => "Wed",
        3 => "Thu",
        4 => "Fri",
        5 => "Sat",
        _ => "Sun",
    }
}

/// Draw the 7-day hourly grid, framed as a redesign card.
pub fn draw(state: &State, scope: Option<Uid>, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    home_hero::card(ui, |ui| grid(state, scope, ui, out));
}

/// Draws the week grid: the header row with the day names, then the hour rows with their events.
fn grid(state: &State, scope: Option<Uid>, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = &state.planner;
    let pal = palette_of(ui);
    let days = week_days(p.selected);
    let occurrences = occurrences_all(&p.sessions, days[0], days[6]);

    // The time column and the seven day columns sit in rows of eight items, so eight gaps go between them.
    let gaps = 8.0 * ui.spacing().item_spacing.x;
    let avail_width = ui.available_width();
    let col_width = ((avail_width - TIME_COL_WIDTH - gaps - SCROLL_BAR_ROOM) / 7.0).max(100.0);

    // Week header row
    ui.horizontal(|ui| {
        ui.allocate_space(vec2(TIME_COL_WIDTH, 26.0));
        for (i, &day) in days.iter().enumerate() {
            let is_today = day == p.today;
            let is_selected = day == p.selected;
            let (rect, resp) = ui.allocate_exact_size(vec2(col_width, 28.0), Sense::click());
            let label = format!("{} {}", weekday_name(i), day.day);
            resp.widget_info(|| WidgetInfo::labeled(Role::Button, true, label.clone()));
            if resp.clicked() {
                out.push(Msg::Plan(PlanMsg::Select(day)));
            }
            if is_selected {
                ui.painter()
                    .rect_filled(rect, 4.0, pal.accent.gamma_multiply(0.18));
            }
            let mut text = RichText::new(label).strong();
            if is_today {
                text = text.color(pal.accent);
            }
            ui.painter().text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                text.text(),
                crate::typo::font(ui, crate::typo::Tier::Label),
                if is_today { pal.accent } else { pal.text },
            );
            if let Some(now) = p.homework_now {
                let due = homework_marks::due_for(p, day, scope);
                homework_marks::draw_dots(ui.painter(), rect, &due, now, &pal);
            }
        }
    });

    ui.separator();

    // Scrollable hourly schedule area
    let params = WeekRowParams {
        state,
        scope,
        days: &days,
        col_width,
        occurrences: &occurrences,
    };
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for hour in START_HOUR..=END_HOUR {
                draw_hour_row(&params, hour, ui, out);
            }
        });
}

/// The shared inputs for drawing an hour row of the week grid: the state and scope, the days, the column width and the occurrences.
struct WeekRowParams<'a> {
    state: &'a State,
    scope: Option<Uid>,
    days: &'a [Date; 7],
    col_width: f32,
    occurrences: &'a [Occurrence],
}
