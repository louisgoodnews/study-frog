use super::*;

/// The card for a tool call that waits for the user's go-ahead; nothing when none waits.
pub fn approval(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(p) = &state.agent.mcp.approval else {
        return;
    };
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let ask = format!(
            "Allow Assistant to run tool {} on server {}?",
            p.call.tool, p.call.server
        );
        ui.label(RichText::new(ask).strong());
        let args = serde_json::to_string_pretty(&p.call.arguments).unwrap_or_default();
        ui.label(RichText::new(args).monospace());
        ui.horizontal(|ui| {
            if kit::primary_button(ui, "Allow this call")
                .on_hover_text("Lets this call run once.")
                .clicked()
            {
                send(out, McpMsg::Approve);
            }
            if ui
                .button("Do not allow")
                .on_hover_text("Refuses this request.")
                .clicked()
            {
                send(out, McpMsg::Deny);
            }
        });
    });
    ui.add_space(8.0);
}
