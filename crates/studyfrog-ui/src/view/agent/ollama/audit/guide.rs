use super::*;
use crate::model::ui_language::{LangState, label};

/// The guide: each step with its commands in copyable blocks; the next step is highlighted.
pub fn guide(lang: &LangState, steps: &[Step], ui: &mut egui::Ui) {
    let pal = palette_of(ui);
    for (n, step) in steps.iter().enumerate() {
        let title = format!("{}. {}", n + 1, step.title);
        let frame = if step.next {
            egui::Frame::new()
                .stroke(egui::Stroke::new(2.0, pal.accent))
                .inner_margin(8.0)
                .corner_radius(6.0)
        } else {
            egui::Frame::new().inner_margin(8.0)
        };
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).strong());
                if step.done {
                    kit::pill(ui, &label(lang, "ui-agent-ollama-step-done"), pal.success);
                } else if step.next {
                    kit::pill(ui, &label(lang, "ui-agent-ollama-step-next"), pal.accent);
                }
            });
            ui.label(RichText::new(&step.note).color(pal.text_weak));
            for cmd in &step.commands {
                command_block(lang, cmd, ui);
            }
        });
    }
}

/// One command in a block with a Copy button.
pub(in super::super) fn command_block(lang: &LangState, cmd: &str, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.add(egui::Label::new(RichText::new(cmd).monospace()).wrap());
        if ui
            .small_button(label(lang, "ui-agent-ollama-copy").into_owned())
            .on_hover_text(label(lang, "ui-agent-ollama-copy-hint").into_owned())
            .clicked()
        {
            ui.ctx().copy_text(cmd.to_owned());
        }
    });
}
