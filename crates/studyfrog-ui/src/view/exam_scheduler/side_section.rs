use super::*;

/// Side-panel section in Calendar showing scheduled exam blocks for `selected` and active exam plans.
pub(in super::super) fn side_section(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = &state.planner;
    let pal = palette_of(ui);
    if ui
        .button("+ Schedule exam")
        .on_hover_text("Creates an exam and schedules its items across a preparation window.")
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
                kit::pill(ui, "exam", pal.accent);
                ui.label(RichText::new(&exam.title).strong());
            });
            ui.label(
                RichText::new(format!(
                    "Exam: {} · {} week(s)",
                    format_date(exam.exam_date),
                    studyfrog_calendar::exam_plan::prep_window_weeks(&exam.window)
                ))
                .color(pal.text_weak),
            );
            if let Some(block) = on_day {
                ui.label(format!(
                    "Scheduled today: {} item(s) ({} new, {} review)",
                    block.item_uids.len(),
                    block.new_count,
                    block.review_count
                ));
                if kit::primary_button(ui, &format!("Rehearse {} items", exam.title))
                    .on_hover_text("Starts a rehearsal run for today's scheduled exam items.")
                    .clicked()
                {
                    send(out, ExamSchedMsg::RehearseBlock(block.item_uids.clone()));
                }
            }
            ui.horizontal_wrapped(|ui| {
                if ui
                    .small_button(format!("Edit {}", exam.title))
                    .on_hover_text("Edits this exam's targets and preparation window.")
                    .clicked()
                {
                    send(out, ExamSchedMsg::OpenEdit(exam.id));
                }
                if ui
                    .small_button(format!("Rebalance {}", exam.title))
                    .on_hover_text("Re-balances remaining exam study blocks from today.")
                    .clicked()
                {
                    send(out, ExamSchedMsg::Rebalance(exam.id));
                }
                if ui
                    .small_button(format!("Delete {}", exam.title))
                    .on_hover_text("Deletes this exam schedule.")
                    .clicked()
                {
                    send(out, ExamSchedMsg::Delete(exam.id));
                }
            });
        });
    }
}
