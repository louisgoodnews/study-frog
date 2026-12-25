//! The second and third column of the home screen: what is coming up and what happened recently.
use eframe::egui::{self, RichText};
use studyfrog_calendar::{exam_plan::ExamPlan, session::event_kind_name};
use studyfrog_core::civil::{format_date, format_minute};
use studyfrog_core::{plan::item_kind_name, uid::Uid};
use studyfrog_service::home::HomeSummary;

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::{Msg, MsgBrowse};
use crate::planner::{PlanMsg, exam_sched::ExamSchedMsg};
use crate::theme::palette_of;
use crate::view::calendar_grid::kind_color;
use crate::view::home::{column_card, run_line};
use crate::view::kit;

/// Draws an item link that opens `uid` on click.
fn item_link(ui: &mut egui::Ui, title: &str, hint: &str, uid: Uid, out: &mut Vec<Msg>) {
    if ui.link(title).on_hover_text(hint).clicked() {
        out.push(Msg::Browse(MsgBrowse::OpenItem(uid)));
    }
}

/// Draws the "Coming up" column with today's study sessions and the exams that are near.
pub(super) fn ahead_column(
    h: &HomeSummary,
    lang: &LangState,
    exams: &[ExamPlan],
    fill: f32,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let l = |k| label(lang, k);
    kit::section(ui, &l("ui-settings-home-coming-up"));
    column_card(ui, fill, |ui| {
        let p = palette_of(ui);
        ui.label(RichText::new(l("ui-settings-home-today")).strong());
        if h.sessions_today.is_empty() && exams.is_empty() {
            ui.weak(l("ui-settings-home-no-sessions"));
        }
        for s in &h.sessions_today {
            let (m0, m1) = (
                format_minute(s.start_minute),
                format_minute((s.start_minute + s.duration_min) % 1440),
            );
            let stack = s
                .stack
                .as_deref()
                .map_or(String::new(), |t| format!(" · {t}"));
            ui.label(format!("{m0}–{m1}  {}{stack}", s.title));
        }
        let (pill, hint) = (
            l("ui-settings-home-pill-exam"),
            l("ui-settings-home-exam-hint"),
        );
        for exam in exams {
            let Some(block) = exam.blocks.first() else {
                continue;
            };
            ui.horizontal_wrapped(|ui| {
                kit::pill(ui, &pill, p.accent);
                let cnt = block.item_uids.len().to_string();
                let txt = label_args(
                    lang,
                    "ui-settings-home-exam-items",
                    &[("title", &exam.title), ("count", &cnt)],
                );
                if ui.link(txt).on_hover_text(hint.as_ref()).clicked() {
                    out.push(Msg::Plan(PlanMsg::ExamSched(ExamSchedMsg::RehearseBlock(
                        block.item_uids.clone(),
                    ))));
                }
            });
        }
        ui.add_space(8.0);
        ui.label(RichText::new(l("ui-settings-home-next-7-days")).strong());
        if h.upcoming.is_empty() {
            ui.weak(l("ui-settings-home-nothing-planned"));
        }
        for u in &h.upcoming {
            ui.horizontal_wrapped(|ui| {
                kit::pill(ui, event_kind_name(u.kind), kind_color(&p, u.kind));
                ui.label(format!(
                    "{} {}  {}",
                    format_date(u.date),
                    format_minute(u.start_minute),
                    u.title
                ));
            });
        }
    });
}

/// Draws the "Recent activity" column with the recently edited items and the recent runs.
pub(super) fn recent_column(
    h: &HomeSummary,
    lang: &LangState,
    fill: f32,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let l = |k| label(lang, k);
    kit::section(ui, &l("ui-settings-home-recent-activity"));
    column_card(ui, fill, |ui| {
        let (p, hint) = (palette_of(ui), l("ui-settings-home-open-item-hint"));
        ui.label(RichText::new(l("ui-settings-home-recently-edited")).strong());
        if h.recent_items.is_empty() {
            ui.weak(l("ui-settings-home-no-items"));
        }
        for i in &h.recent_items {
            ui.horizontal_wrapped(|ui| {
                kit::pill(ui, item_kind_name(i.kind), p.text_weak);
                item_link(ui, &i.title, &hint, i.uid, out);
            });
        }
        ui.add_space(8.0);
        ui.label(RichText::new(l("ui-settings-home-recent-runs")).strong());
        if h.recent_runs.is_empty() {
            ui.weak(l("ui-settings-home-not-rehearsed"));
        }
        for r in &h.recent_runs {
            ui.label(run_line(lang, h.now_ms, r));
        }
    });
}

/// The card of the items the user knows least, each a link with the reasons.
pub(super) fn attention_card(
    h: &HomeSummary,
    lang: &LangState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    if h.attention.is_empty() {
        return;
    }
    let hint = label(lang, "ui-settings-home-open-item-hint");
    kit::section(ui, &label(lang, "ui-settings-home-needs-attention"));
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        for a in &h.attention {
            ui.horizontal_wrapped(|ui| {
                item_link(ui, &a.title, &hint, a.uid, out);
                ui.weak(a.reasons.join(" · "));
            });
        }
    });
}
