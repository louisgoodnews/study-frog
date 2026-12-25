use super::*;
use crate::view::games::{lang_text, lang_text_args};

/// Side-panel section in Calendar showing scheduled exam blocks for `selected` and active exam plans.
pub(in super::super) fn side_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = &state.planner;
    let pal = palette_of(ui);
    let lang = &state.lang;
    if ui
        .button(lang_text(lang, "games-sched-side-add"))
        .on_hover_text(lang_text(lang, "games-sched-side-add-hint"))
        .clicked()
    {
        send(out, ExamSchedMsg::OpenNew);
    }

    for exam in &p.exam_plans {
        let on_day = exam.blocks.iter().find(|b| b.date == p.selected);
        ui.add_space(6.0);
        home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                kit::pill(ui, &lang_text(lang, "games-sched-pill"), pal.accent);
                ui.label(RichText::new(&exam.title).strong());
            });
            let date = format_date(exam.exam_date);
            let weeks = studyfrog_calendar::exam_plan::prep_window_weeks(&exam.window).to_string();
            ui.label(
                RichText::new(lang_text_args(
                    lang,
                    "games-sched-side-meta",
                    &[("date", &date), ("weeks", &weeks)],
                ))
                .color(pal.text_weak),
            );
            if let Some(block) = on_day {
                let items = block.item_uids.len().to_string();
                let new_c = block.new_count.to_string();
                let rev_c = block.review_count.to_string();
                ui.label(lang_text_args(
                    lang,
                    "games-sched-side-today",
                    &[("items", &items), ("new", &new_c), ("review", &rev_c)],
                ));
                let rehearse_lbl =
                    lang_text_args(lang, "games-sched-side-rehearse", &[("title", &exam.title)]);
                if kit::primary_button(ui, &rehearse_lbl)
                    .on_hover_text(lang_text(lang, "games-sched-side-rehearse-hint"))
                    .clicked()
                {
                    send(out, ExamSchedMsg::RehearseBlock(block.item_uids.clone()));
                }
            }
            ui.horizontal_wrapped(|ui| {
                let edit_lbl =
                    lang_text_args(lang, "games-sched-side-edit", &[("title", &exam.title)]);
                if ui
                    .small_button(edit_lbl)
                    .on_hover_text(lang_text(lang, "games-sched-side-edit-hint"))
                    .clicked()
                {
                    send(out, ExamSchedMsg::OpenEdit(exam.id));
                }
                let reb_lbl = lang_text_args(
                    lang,
                    "games-sched-side-rebalance",
                    &[("title", &exam.title)],
                );
                if ui
                    .small_button(reb_lbl)
                    .on_hover_text(lang_text(lang, "games-sched-side-rebalance-hint"))
                    .clicked()
                {
                    send(out, ExamSchedMsg::Rebalance(exam.id));
                }
                let del_lbl =
                    lang_text_args(lang, "games-sched-side-delete", &[("title", &exam.title)]);
                if ui
                    .small_button(del_lbl)
                    .on_hover_text(lang_text(lang, "games-sched-side-delete-hint"))
                    .clicked()
                {
                    send(out, ExamSchedMsg::Delete(exam.id));
                }
            });
        });
    }
}
