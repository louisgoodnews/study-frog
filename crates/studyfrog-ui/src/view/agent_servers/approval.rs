use super::*;
use crate::model::ui_language::{label, label_args};

/// The card for a tool call that waits for the user's go-ahead; nothing when none waits.
pub fn approval(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(p) = &state.agent.mcp.approval else {
        return;
    };
    let lang = &state.lang;
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let ask = label_args(
            lang,
            "ui-agent-mcp-approve-ask",
            &[("tool", &p.call.tool), ("server", &p.call.server)],
        );
        ui.label(RichText::new(ask).strong());
        let args = serde_json::to_string_pretty(&p.call.arguments).unwrap_or_default();
        ui.label(RichText::new(args).monospace());
        ui.horizontal(|ui| {
            if kit::primary_button(ui, &label(lang, "ui-agent-mcp-approve-allow"))
                .on_hover_text(label(lang, "ui-agent-mcp-approve-allow-hint").into_owned())
                .clicked()
            {
                send(out, McpMsg::Approve);
            }
            if ui
                .button(label(lang, "ui-agent-mcp-approve-deny").into_owned())
                .on_hover_text(label(lang, "ui-agent-mcp-approve-deny-hint").into_owned())
                .clicked()
            {
                send(out, McpMsg::Deny);
            }
        });
    });
    ui.add_space(8.0);
}
