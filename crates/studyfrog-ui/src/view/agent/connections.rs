use super::*;

/// The models that were connected, and the form for a new one.
pub(in super::super) fn connections(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let a = &state.agent;
    let weak = palette_of(ui).text_weak;
    ui.label(RichText::new("Connect a model that runs on this computer (Ollama and similar) or at a provider (OpenAI, Anthropic and similar). The assistant only proposes changes; you decide what is applied. API keys are kept in a private file in your config folder, never in the vault.").color(weak));
    ollama::panel(state, ui, out);
    ui.add_space(8.0);
    if let Some(e) = &a.connections.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    for p in &a.connections.providers {
        home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            let in_use = a.selected.as_deref() == Some(p.name.as_str());
            ui.horizontal(|ui| {
                ui.label(RichText::new(&p.name).strong());
                kit::pill(ui, protocol_name(p.protocol), weak);
                ui.label(
                    RichText::new(format!("{} · {}", p.model, host_of(&p.base_url))).color(weak),
                );
            });
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(in_use, format!("Use {}", p.name))
                    .on_hover_text("Uses this connection for the chat and the other parts.")
                    .clicked()
                {
                    send(out, AgentMsg::Select(p.name.clone()));
                }
                if is_local(p) {
                    ui.label(RichText::new("runs on this computer").color(weak));
                } else {
                    let mut allowed = p.allowed;
                    let text = format!(
                        "Allow sending text from my vault to {}",
                        host_of(&p.base_url)
                    );
                    if ui.checkbox(&mut allowed, text).changed() {
                        send(out, AgentMsg::Allow(p.name.clone(), allowed));
                    }
                    let key = if a.connections.with_key.contains(&p.name) {
                        "API key saved"
                    } else {
                        "no API key"
                    };
                    ui.label(RichText::new(key).color(weak));
                }
                if ui
                    .small_button(format!("Remove {}", p.name))
                    .on_hover_text("Removes this key from the list; it can be added again.")
                    .clicked()
                {
                    send(out, AgentMsg::RemoveConnection(p.name.clone()));
                }
            });
            crate::view::agent_conn_test::row(a, p, ui, out);
        });
        ui.add_space(8.0);
    }
    crate::view::agent_mcp::snippet(state, ui);
    new_connection(state, ui, out);
    crate::view::agent_servers::servers(state, ui, out);
}

/// One button per model the chosen protocol suggests; a click fills in the Model field.
pub(in super::super) fn suggested_models(f: &ConnForm, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let models = default_models(f.protocol);
    if models.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label("Suggested models:");
        for model in models {
            if ui
                .selectable_label(f.model == *model, *model)
                .on_hover_text("Fills in the Model field with this model.")
                .clicked()
            {
                send(out, AgentMsg::Form(FormEdit::Model((*model).to_owned())));
            }
        }
    });
}
