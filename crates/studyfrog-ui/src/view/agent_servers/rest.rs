use super::*;

/// Draws the card of one configured MCP server with its location and its controls.
pub(in crate::view::agent_servers) fn server_card(
    state: &State,
    s: &McpServer,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let weak = palette_of(ui).text_weak;
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(&s.name).strong());
            ui.label(RichText::new(where_it_is(s)).color(weak));
        });
        ui.horizontal_wrapped(|ui| {
            let mut on = s.enabled;
            if ui.checkbox(&mut on, format!("Use {}", s.name)).changed() {
                send(out, McpMsg::Enable(s.name.clone(), on));
            }
            let mut trust = s.trust_read_only;
            if ui
                .checkbox(
                    &mut trust,
                    format!("Run read-only tools of {} without asking", s.name),
                )
                .changed()
            {
                send(out, McpMsg::Trust(s.name.clone(), trust));
            }
            if let (false, McpTransport::Http { url }) = (server_is_local(s), &s.transport) {
                let mut allowed = s.allowed;
                if ui
                    .checkbox(
                        &mut allowed,
                        format!("Allow sending text to {}", host_of(url)),
                    )
                    .changed()
                {
                    send(out, McpMsg::Allow(s.name.clone(), allowed));
                }
            }
        });
        ui.horizontal(|ui| {
            let can = !state.agent.busy;
            if ui
                .add_enabled(can, egui::Button::new(format!("Discover {}", s.name)))
                .on_hover_text("Looks for more items like this.")
                .clicked()
            {
                send(out, McpMsg::Discover(s.name.clone()));
            }
            if ui
                .small_button(format!("Remove {}", s.name))
                .on_hover_text("Removes this server from the list; it can be added again.")
                .clicked()
            {
                send(out, McpMsg::RemoveServer(s.name.clone()));
            }
        });
        if let Some(d) = state.agent.mcp.found.iter().find(|d| d.server == s.name) {
            offered(d, ui);
        }
    });
}

/// The section; always shown, so a first server can be added.
pub fn servers(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let m = &state.agent.mcp;
    ui.add_space(8.0);
    kit::section(ui, "Tool servers (MCP)");
    ui.label(RichText::new("Let the assistant use tools of other MCP servers, such as a literature search or a citation manager. A tool that may change something always asks you first.").color(palette_of(ui).text_weak));
    for s in &m.servers {
        server_card(state, s, ui, out);
        ui.add_space(6.0);
    }
    kit::group(ui, "New tool server", |ui| {
        if let Some(t) = text_field(ui, "Server name", &m.form.name, "e.g. zotero", 1) {
            send(out, McpMsg::FormName(t));
        }
        let hint = "a program such as npx -y some-mcp-server, or an http:// address";
        if let Some(t) = text_field(ui, "Program or address", &m.form.line, hint, 1) {
            send(out, McpMsg::FormLine(t));
        }
        if kit::quiet_button(ui, "Add tool server")
            .on_hover_text("Adds a tool server the assistant can use.")
            .clicked()
        {
            send(out, McpMsg::AddServer);
        }
    });
}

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
