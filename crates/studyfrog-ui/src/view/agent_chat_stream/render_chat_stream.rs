use super::*;
use crate::view::image::placeholder;

/// Renders the real-time chat stream, handling pulsing prefill feedback and live tokens.
pub fn render_chat_stream(ui: &mut egui::Ui, state: &ChatStreamState, p: &Palette) {
    let now = ui.input(|i| i.time);

    // 1. Render accumulated response card if tokens exist
    if !state.buffer.is_empty() {
        egui::Frame::new()
            .fill(p.surface)
            .stroke(egui::Stroke::new(1.0, p.border))
            .corner_radius(6)
            .inner_margin(8)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.label(
                    RichText::new(placeholder("ui-agent-chat-assistant", &[]))
                        .small()
                        .strong()
                        .color(p.text_weak),
                );
                ui.add_space(2.0);

                let display_text = if state.is_streaming && !state.is_thinking {
                    let cursor_active = (now * 2.5).sin() > 0.0;
                    if cursor_active {
                        format!("{}_", state.buffer)
                    } else {
                        format!("{} ", state.buffer)
                    }
                } else {
                    state.buffer.clone()
                };

                ui.add(egui::Label::new(RichText::new(display_text).color(p.text)).wrap());
            });

        ui.add_space(6.0);
    }

    // 2. Render pulsing prefill / thinking indicator during prefill phase
    if state.is_thinking {
        let pulse = ((now * 3.5).sin().abs() as f32).clamp(0.25, 1.0);
        let pulse_alpha = (70.0 + pulse * 185.0) as u8;
        let pulse_color = tint(p.accent, pulse_alpha);

        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(
                RichText::new(placeholder("ui-agent-stream-thinking", &[]))
                    .italics()
                    .color(pulse_color),
            );
        });
        ui.add_space(4.0);

        // Keep egui loop animating smoothly during thinking
        ui.ctx().request_repaint();
    } else if state.is_streaming {
        // Continuous repaint for smooth token cursor blinking
        ui.ctx().request_repaint();
    }

    // 3. Render streaming error if encountered
    if let Some(err) = &state.error {
        egui::Frame::new()
            .fill(tint(p.danger, 25))
            .stroke(egui::Stroke::new(1.0, p.danger))
            .corner_radius(6)
            .inner_margin(8)
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(placeholder("ui-agent-stream-error", &[]))
                            .strong()
                            .color(p.danger),
                    );
                    ui.label(RichText::new(err).color(p.danger));
                });
            });
        ui.add_space(6.0);
    }
}
