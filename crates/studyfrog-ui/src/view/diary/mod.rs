//! Diary screen view: entries, calendar, editor form, and settings.

pub mod calendar;
pub mod editor;
pub mod editor_ratings;
pub mod home_hint;
pub mod list;
pub mod settings;

use eframe::egui::{self, RichText, Role, WidgetInfo};

use crate::diary_msg::DiaryMsg;
use crate::diary_types::DiaryViewMode;
use crate::model::ui_language::{LangState, label};
use crate::msg::Msg;
use crate::state::State;
use crate::view::gradient_panel;

/// The height of the headline panel, in points.
const HEADER_HEIGHT: f32 = 64.0;

/// Pushes a diary message onto the output.
fn diary_msg(out: &mut Vec<Msg>, m: DiaryMsg) {
    out.push(Msg::Diary(m));
}

/// Draw the entire Diary screen.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    studyfrog_logging::debug!("diary shown");
    let _timer = studyfrog_debugging::timed("ui", "diary draw");
    if state.diary.active_entry.is_some() {
        editor::draw(state, ui, out);
        return;
    }

    headline(&state.lang, ui);
    ui.add_space(8.0);
    header_bar(state, ui, out);
    ui.add_space(12.0);

    match state.diary.view_mode {
        DiaryViewMode::List => list::draw(state, ui, out),
        DiaryViewMode::MonthCalendar => calendar::draw(state, ui, out),
    }
}

/// The screen's title on the gradient panel (EPIC-070, STORY-0229).
fn headline(lang: &LangState, ui: &mut egui::Ui) {
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.label(
            RichText::new(label(lang, "diary-screen-title"))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
    });
}

/// Draws the diary toolbar: the list and month-calendar view switch and the new-entry button.
fn header_bar(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.horizontal(|ui| {
        let list_sel = state.diary.view_mode == DiaryViewMode::List;
        let list_btn = ui
            .selectable_label(list_sel, label(lang, "diary-view-list"))
            .on_hover_text(label(lang, "diary-view-list-hint"));
        let list_a11y = label(lang, "diary-view-list-a11y");
        list_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, list_a11y.as_ref()));
        if list_btn.clicked() {
            diary_msg(out, DiaryMsg::SetViewMode(DiaryViewMode::List));
        }

        let cal_sel = state.diary.view_mode == DiaryViewMode::MonthCalendar;
        let cal_btn = ui
            .selectable_label(cal_sel, label(lang, "diary-view-calendar"))
            .on_hover_text(label(lang, "diary-view-calendar-hint"));
        let cal_a11y = label(lang, "diary-view-calendar-a11y");
        cal_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, cal_a11y.as_ref()));
        if cal_btn.clicked() {
            diary_msg(out, DiaryMsg::SetViewMode(DiaryViewMode::MonthCalendar));
        }

        ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
            let new_btn =
                crate::view::kit::primary_button(ui, label(lang, "diary-new-entry").as_ref())
                    .on_hover_text(label(lang, "diary-new-entry-hint"));
            let new_a11y = label(lang, "diary-new-entry-a11y");
            new_btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, new_a11y.as_ref()));
            if new_btn.clicked() {
                diary_msg(out, DiaryMsg::NewEntry(state.diary.selected_date));
            }
        });
    });
}
