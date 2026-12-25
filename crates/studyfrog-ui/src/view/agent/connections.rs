use super::*;
use crate::agent_types::ollama::{LOCAL_NAME, local_display_name};
use crate::model::ui_language::{LangState, label, label_args};

/// The models that were connected, and the form for a new one.
pub(in super::super) fn connections(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let a = &state.agent;
    let lang = &state.lang;
    let weak = palette_of(ui).text_weak;
    ui.label(RichText::new(label(lang, "ui-agent-conn-intro")).color(weak));
    ollama::panel(state, ui, out);
    ui.add_space(8.0);
    if let Some(e) = &a.connections.error {
        ui.colored_label(ui.visuals().error_fg_color, e);
    }
    for p in &a.connections.providers {
        home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            let in_use = a.selected.as_deref() == Some(p.name.as_str());
            let host = host_of(&p.base_url);
            let display_name = if p.name == LOCAL_NAME {
                local_display_name(lang)
            } else {
                std::borrow::Cow::Borrowed(p.name.as_str())
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(display_name.as_ref()).strong());
                kit::pill(ui, protocol_name(p.protocol), weak);
                ui.label(
                    RichText::new(label_args(
                        lang,
                        "ui-agent-conn-model-host",
                        &[("model", &p.model), ("host", host)],
                    ))
                    .color(weak),
                );
            });
            ui.horizontal(|ui| {
                if ui
                    .selectable_label(
                        in_use,
                        label_args(
                            lang,
                            "ui-agent-conn-use",
                            &[("name", display_name.as_ref())],
                        ),
                    )
                    .on_hover_text(label(lang, "ui-agent-conn-use-hint").into_owned())
                    .clicked()
                {
                    send(out, AgentMsg::Select(p.name.clone()));
                }
                if is_local(p) {
                    ui.label(RichText::new(label(lang, "ui-agent-conn-local")).color(weak));
                } else {
                    let mut allowed = p.allowed;
                    let text = label_args(lang, "ui-agent-conn-allow", &[("host", host)]);
                    if ui.checkbox(&mut allowed, text).changed() {
                        send(out, AgentMsg::Allow(p.name.clone(), allowed));
                    }
                    let key_id = if a.connections.with_key.contains(&p.name) {
                        "ui-agent-conn-key-saved"
                    } else {
                        "ui-agent-conn-no-key"
                    };
                    ui.label(RichText::new(label(lang, key_id)).color(weak));
                }
                if ui
                    .small_button(label_args(
                        lang,
                        "ui-agent-conn-remove",
                        &[("name", display_name.as_ref())],
                    ))
                    .on_hover_text(label(lang, "ui-agent-conn-remove-hint").into_owned())
                    .clicked()
                {
                    send(out, AgentMsg::RemoveConnection(p.name.clone()));
                }
            });
            crate::view::agent_conn_test::row(lang, a, p, ui, out);
        });
        ui.add_space(8.0);
    }
    crate::view::agent_mcp::snippet(state, ui);
    new_connection(state, ui, out);
    crate::view::agent_servers::servers(state, ui, out);
}

/// One button per model the chosen protocol suggests; a click fills in the Model field.
pub(in super::super) fn suggested_models(
    lang: &LangState,
    f: &ConnForm,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let models = default_models(f.protocol);
    if models.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        ui.label(label(lang, "ui-agent-conn-suggested"));
        for model in models {
            if ui
                .selectable_label(f.model == *model, *model)
                .on_hover_text(label(lang, "ui-agent-conn-suggested-hint").into_owned())
                .clicked()
            {
                send(out, AgentMsg::Form(FormEdit::Model((*model).to_owned())));
            }
        }
    });
}
