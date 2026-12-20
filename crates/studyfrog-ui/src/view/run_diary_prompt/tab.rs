//! The diary prompt card on the run summary screen: the drawing entry point and the saved card.

use super::*;

/// Draw the post-rehearsal diary prompt card on the run summary screen.
pub fn draw(state: &State, run: &RunView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let prompt_opt = run.diary_prompt.as_ref();
    if let Some(p) = prompt_opt {
        if p.skipped {
            return;
        }
        if p.saved {
            draw_saved_card(ui, out);
            return;
        }
    }
    let data = run
        .diary_prompt
        .clone()
        .unwrap_or_else(|| crate::diary_prompt::prompt_new(state, run));

    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal_wrapped(|ui| {
            ui.label(
                RichText::new("Log your session in the diary?")
                    .size(crate::typo::size(ui, crate::typo::Tier::Body))
                    .strong(),
            );
            let mut parts = vec![
                format!("Date: {}", format_date(data.date)),
                format!("Duration: {} min", data.study_minutes),
                format!("Run: {}", format_ulid(data.run_uid)),
            ];
            if !data.stacks.is_empty() {
                parts.push(format!("Stack: {}", data.stacks.join(", ")));
            }
            parts.push(format!("{} items reviewed", data.items.len()));
            ui.weak(parts.join("  ·  "));
        });
        ui.add_space(2.0);
        draw_scales(state, &data, ui, out);
        ui.add_space(2.0);
        draw_reflection_input(&data, ui, out);
        ui.add_space(4.0);
        draw_actions(ui, out);
    });
}

/// The card shown after the diary entry is saved, with a button to dismiss it.
fn draw_saved_card(ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let p = palette_of(ui);
    kit::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(
                RichText::new("Session logged in diary.")
                    .color(p.success)
                    .strong(),
            );
            ui.with_layout(crate::view::mirror::end(ui, egui::Align::Center), |ui| {
                let btn = ui.button("Dismiss").on_hover_text("Hides this message.");
                btn.widget_info(|| WidgetInfo::labeled(Role::Button, true, "Dismiss"));
                if btn.clicked() {
                    out.push(Msg::Diary(DiaryMsg::PromptSkip));
                }
            });
        });
    });
}
