use super::*;

/// Draws the card for a new assistant connection: the protocol choice and the name, address, model and key fields.
pub(in super::super) fn new_connection(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let f = &state.agent.form;
    ui.add_space(8.0);
    home_hero::card(ui, |ui| {
        ui.label(RichText::new("New connection").strong());
        ui.horizontal(|ui| {
            for p in PROTOCOLS {
                if ui
                    .selectable_label(f.protocol == p, protocol_name(p))
                    .on_hover_text("Chooses this kind of service for the new connection.")
                    .clicked()
                {
                    send(out, AgentMsg::Form(FormEdit::Protocol(p)));
                }
            }
        });
        for (label, value, hint, make) in [
            (
                "Connection name",
                &f.name,
                "e.g. Local Llama",
                FormEdit::Name as fn(String) -> FormEdit,
            ),
            ("Address", &f.base_url, "", FormEdit::BaseUrl),
            (
                "Model",
                &f.model,
                "e.g. llama3.2 or gpt-4o",
                FormEdit::Model,
            ),
        ] {
            if let Some(t) = text_field(ui, label, value, hint, 1) {
                send(out, AgentMsg::Form(make(t)));
            }
        }
        suggested_models(f, ui, out);
        let name = ui.label("API key (not needed for a local model)");
        let mut key = f.key.clone();
        let edit = egui::TextEdit::singleline(&mut key)
            .password(true)
            .desired_width(f32::INFINITY);
        if ui.add(edit).labelled_by(name.id).changed() {
            send(out, AgentMsg::Form(FormEdit::Key(key)));
        }
        ui.add_space(4.0);
        if kit::primary_button(ui, "Add connection")
            .on_hover_text("Adds a connection to a service.")
            .clicked()
        {
            send(out, AgentMsg::AddConnection);
        }
    });
}
