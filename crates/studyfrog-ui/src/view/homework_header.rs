//! The homework headline and tab row in the redesign style (EPIC-073, STORY-0236): the title and a summary of the
//! tab in view on the gradient panel, then the status tabs with the rail highlight. The same tabs, messages and
//! labels as before; only the drawing changes.

use eframe::egui::{self, RichText};
use studyfrog_calendar::homework_query::{HOMEWORK_TABS, HomeworkTab, planner_order, tab_filter};
use studyfrog_core::civil::LocalTime;

use crate::homework_msg::HomeworkMsg;
use crate::model::ui_language::{label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::palette_of;
use crate::theme::style::style_of;
use crate::view::{gradient_panel, kit};

/// The height of the headline panel, in points.
const HEADER_HEIGHT: f32 = 96.0;

/// The catalogue key of a status tab.
fn tab_key(tab: HomeworkTab) -> &'static str {
    match tab {
        HomeworkTab::All => "calendar-homework-tab-all",
        HomeworkTab::Active => "calendar-homework-tab-active",
        HomeworkTab::DueToday => "calendar-homework-tab-due-today",
        HomeworkTab::Overdue => "calendar-homework-tab-overdue",
        HomeworkTab::Completed => "calendar-homework-tab-completed",
    }
}

/// "Active: 4 items" for the tab and subject in view, or a loading note before the clock is known.
fn summary(state: &State, now: Option<LocalTime>) -> String {
    let lang = &state.lang;
    let Some(now) = now else {
        return label(lang, "calendar-homework-loading").into_owned();
    };
    let ui_state = &state.planner.homework_ui;
    let filter = tab_filter(ui_state.tab, ui_state.subject);
    let count = planner_order(&state.planner.homework, &filter, now).len();
    let tab = label(lang, tab_key(ui_state.tab));
    let key = match count {
        1 => "calendar-homework-summary-one",
        _ => "calendar-homework-summary-other",
    };
    label_args(lang, key, &[("tab", &tab), ("count", &count.to_string())])
}

/// The title and the summary of the tab in view, on the gradient panel.
pub(super) fn headline(state: &State, now: Option<LocalTime>, ui: &mut egui::Ui) {
    let text = summary(state, now);
    gradient_panel::panel(ui, HEADER_HEIGHT, |ui, s| {
        ui.label(
            RichText::new(label(&state.lang, "calendar-homework-heading"))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
        ui.label(RichText::new(text).color(s.gradient_text));
    });
}

/// The status tabs, with the rail highlight on the one in view, then the action that starts a new item.
pub(super) fn tab_row(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let current = state.planner.homework_ui.tab;
    let p = palette_of(ui);
    let s = style_of(&p);
    ui.horizontal_wrapped(|ui| {
        for tab in HOMEWORK_TABS {
            let selected = tab == current;
            let text = if selected { p.accent } else { p.text };
            let fill = if selected { s.rail_active } else { s.rail };
            let button =
                egui::Button::new(RichText::new(label(lang, tab_key(tab))).color(text)).fill(fill);
            if ui
                .add(button)
                .on_hover_text(label(lang, "calendar-homework-tab-hint"))
                .clicked()
                && !selected
            {
                out.push(Msg::Homework(HomeworkMsg::Tab(tab)));
            }
        }
        if kit::primary_button(ui, &label(lang, "calendar-homework-new"))
            .on_hover_text(label(lang, "calendar-homework-new-hint"))
            .clicked()
        {
            out.push(Msg::Homework(HomeworkMsg::New));
        }
    });
}
