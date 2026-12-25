use super::*;
use crate::model::ui_language::{LangState, label as tr, label_args as tra};

/// Pushes an MCP server message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: McpMsg) {
    out.push(Msg::Agent(AgentMsg::Mcp(m)));
}

/// Returns where an MCP server runs: the command it starts or the address it connects to.
pub(in super::super) fn where_it_is(lang: &LangState, s: &McpServer) -> String {
    match &s.transport {
        McpTransport::Stdio { command, args } => tra(
            lang,
            "ui-agent-mcp-runs",
            &[("command", command), ("args", &args.join(" "))],
        ),
        McpTransport::Http { url } => url.clone(),
    }
}

/// Draws the servers that discovery found and offers to add them.
pub(in super::super) fn offered(lang: &LangState, d: &Discovered, ui: &mut egui::Ui) {
    let weak = palette_of(ui).text_weak;
    let (t, r, p) = (
        d.tools.len().to_string(),
        d.resources.len().to_string(),
        d.prompts.len().to_string(),
    );
    let args = [
        ("info", d.info.as_str()),
        ("tools", &t),
        ("resources", &r),
        ("prompts", &p),
    ];
    ui.label(RichText::new(tra(lang, "ui-agent-mcp-discovered", &args)).color(weak));
    for t in &d.tools {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(&t.name).strong());
            let key = match (t.read_only, t.destructive) {
                (true, _) => "ui-agent-mcp-badge-readonly",
                (false, true) => "ui-agent-mcp-badge-delete",
                (false, false) => "ui-agent-mcp-badge-changes",
            };
            kit::pill(ui, &tr(lang, key), weak);
            ui.label(RichText::new(&t.description).color(weak));
        });
    }
    for r in &d.resources {
        ui.label(RichText::new(tra(lang, "ui-agent-mcp-resource", &[("name", r)])).color(weak));
    }
    for p in &d.prompts {
        ui.label(RichText::new(tra(lang, "ui-agent-mcp-prompt", &[("name", p)])).color(weak));
    }
}

/// Draws the card of one configured MCP server with its location and its controls.
pub(in super::super) fn server_card(
    state: &State,
    s: &McpServer,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let (weak, lang) = (palette_of(ui).text_weak, &state.lang);
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.horizontal(|ui| {
            ui.label(RichText::new(&s.name).strong());
            ui.label(RichText::new(where_it_is(lang, s)).color(weak));
        });
        ui.horizontal_wrapped(|ui| {
            let (mut on, mut trust) = (s.enabled, s.trust_read_only);
            let u_l = tra(lang, "ui-agent-conn-use", &[("name", &s.name)]);
            if ui.checkbox(&mut on, u_l).changed() {
                send(out, McpMsg::Enable(s.name.clone(), on));
            }
            let t_l = tra(lang, "ui-agent-mcp-trust", &[("name", &s.name)]);
            if ui.checkbox(&mut trust, t_l).changed() {
                send(out, McpMsg::Trust(s.name.clone(), trust));
            }
            if let (false, McpTransport::Http { url }) = (server_is_local(s), &s.transport) {
                let mut allowed = s.allowed;
                let a_l = tra(lang, "ui-agent-mcp-allow", &[("host", host_of(url))]);
                if ui.checkbox(&mut allowed, a_l).changed() {
                    send(out, McpMsg::Allow(s.name.clone(), allowed));
                }
            }
        });
        ui.horizontal(|ui| {
            let disc = tra(lang, "ui-agent-mcp-discover", &[("name", &s.name)]);
            if ui
                .add_enabled(!state.agent.busy, egui::Button::new(disc))
                .on_hover_text(tr(lang, "ui-agent-mcp-discover-hint").into_owned())
                .clicked()
            {
                send(out, McpMsg::Discover(s.name.clone()));
            }
            if ui
                .small_button(tra(lang, "ui-agent-conn-remove", &[("name", &s.name)]))
                .on_hover_text(tr(lang, "ui-agent-mcp-remove-hint").into_owned())
                .clicked()
            {
                send(out, McpMsg::RemoveServer(s.name.clone()));
            }
        });
        if let Some(d) = state.agent.mcp.found.iter().find(|d| d.server == s.name) {
            offered(lang, d, ui);
        }
    });
}

/// The section; always shown, so a first server can be added.
pub fn servers(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (m, lang) = (&state.agent.mcp, &state.lang);
    ui.add_space(8.0);
    kit::section(ui, &tr(lang, "ui-agent-mcp-servers-heading"));
    ui.label(RichText::new(tr(lang, "ui-agent-mcp-servers-intro")).color(palette_of(ui).text_weak));
    for s in &m.servers {
        server_card(state, s, ui, out);
        ui.add_space(6.0);
    }
    kit::group(ui, &tr(lang, "ui-agent-mcp-new-heading"), |ui| {
        let tf = |ui: &mut egui::Ui, k, v, h| text_field(ui, &tr(lang, k), v, &tr(lang, h), 1);
        if let Some(t) = tf(
            ui,
            "ui-agent-mcp-new-name",
            &m.form.name,
            "ui-agent-mcp-new-name-hint",
        ) {
            send(out, McpMsg::FormName(t));
        }
        if let Some(t) = tf(
            ui,
            "ui-agent-mcp-new-line",
            &m.form.line,
            "ui-agent-mcp-new-line-hint",
        ) {
            send(out, McpMsg::FormLine(t));
        }
        if kit::quiet_button(ui, &tr(lang, "ui-agent-mcp-new-add"))
            .on_hover_text(tr(lang, "ui-agent-mcp-new-add-hint").into_owned())
            .clicked()
        {
            send(out, McpMsg::AddServer);
        }
    });
}
