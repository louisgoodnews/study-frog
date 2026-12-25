//! Simple conversational chat with the connected assistant model.

use eframe::egui::{self, Key, RichText, TextEdit};
use studyfrog_agent::provider::Role;

use crate::agent_types::{AgentMsg, AgentTab, selected_provider};
use crate::model::ui_language::{label as tr, label_args as tr_args};
use crate::msg::Msg;
use crate::state::State;
use crate::theme::{palette_of, tint};
use crate::view::{home_hero, kit};

/// Pushes an agent message onto the output.
fn send(out: &mut Vec<Msg>, m: AgentMsg) {
    out.push(Msg::Agent(m));
}

/// The chat interface tab.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (a, lang, pal) = (&state.agent, &state.lang, palette_of(ui));
    let weak = pal.text_weak;
    let provider = selected_provider(a);
    if provider.is_none() {
        home_hero::card(ui, |ui| {
            ui.label(RichText::new(tr(lang, "ui-agent-chat-no-model")).strong());
            ui.label(RichText::new(tr(lang, "ui-agent-chat-no-model-hint")).color(weak));
            ui.add_space(4.0);
            if ui
                .button(tr(lang, "ui-agent-chat-go-connections").into_owned())
                .on_hover_text(tr(lang, "ui-agent-chat-go-connections-hint").into_owned())
                .clicked()
            {
                send(out, AgentMsg::Tab(AgentTab::Connections));
            }
        });
        return;
    }
    if let Some(p) = &provider {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(tr_args(lang, "ui-agent-chat-with", &[("name", &p.name)])).strong(),
            );
            kit::pill(ui, &p.model, weak);
            if !a.chat_messages.is_empty()
                && ui
                    .small_button(tr(lang, "ui-agent-chat-clear").into_owned())
                    .on_hover_text(tr(lang, "ui-agent-chat-clear-hint").into_owned())
                    .clicked()
            {
                send(out, AgentMsg::ChatClear);
            }
        });
    }
    ui.add_space(6.0);
    let scroll_height = (ui.available_height() - 90.0).max(180.0);
    egui::ScrollArea::vertical()
        .max_height(scroll_height)
        .auto_shrink([false, false])
        .stick_to_bottom(true)
        .show(ui, |ui| {
            if a.chat_messages.is_empty() {
                ui.add_space(20.0);
                ui.weak(tr(lang, "ui-agent-chat-empty"));
            }
            for m in &a.chat_messages {
                let is_user = m.role == Role::User;
                let fill = if is_user {
                    tint(pal.accent, 20)
                } else {
                    pal.surface
                };
                egui::Frame::new()
                    .fill(fill)
                    .corner_radius(6)
                    .inner_margin(8)
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        let key = if is_user {
                            "ui-agent-chat-you"
                        } else {
                            "ui-agent-chat-assistant"
                        };
                        let color = if is_user { pal.accent } else { weak };
                        ui.label(RichText::new(tr(lang, key)).small().strong().color(color));
                        ui.add_space(2.0);
                        ui.add(egui::Label::new(&m.content).wrap());
                    });
                ui.add_space(6.0);
            }
            if a.chat_busy {
                ui.horizontal(|ui| {
                    ui.spinner();
                    ui.weak(tr(lang, "ui-agent-chat-thinking"));
                });
            }
        });
    ui.add_space(8.0);
    let mut text = a.chat_input.clone();
    let can_send = !a.chat_busy && !text.trim().is_empty();
    ui.horizontal(|ui| {
        let input_width = (ui.available_width() - 80.0).max(120.0);
        let resp = ui.add(
            TextEdit::singleline(&mut text)
                .desired_width(input_width)
                .hint_text(tr(lang, "ui-agent-chat-input-hint").into_owned()),
        );
        let a11y = tr(lang, "ui-agent-chat-input-a11y");
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::TextInput, true, a11y.as_ref()));
        if resp.changed() {
            send(out, AgentMsg::ChatInput(text.clone()));
        }
        let enter = ui.input(|i| i.key_pressed(Key::Enter));
        let send_clicked = ui
            .add_enabled(
                can_send,
                egui::Button::new(tr(lang, "ui-agent-chat-send").into_owned()),
            )
            .on_hover_text(tr(lang, "ui-agent-chat-send-hint").into_owned())
            .clicked();
        if can_send && (send_clicked || (resp.lost_focus() && enter)) {
            send(out, AgentMsg::ChatSend);
        }
    });
}
