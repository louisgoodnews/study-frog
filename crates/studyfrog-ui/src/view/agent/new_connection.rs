use super::*;
use crate::model::ui_language::label;

/// Draws the card for a new assistant connection: the protocol choice and the name, address, model and key fields.
pub(in super::super) fn new_connection(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let f = &state.agent.form;
    let lang = &state.lang;
    ui.add_space(8.0);
    home_hero::card(ui, |ui| {
        ui.label(RichText::new(label(lang, "ui-agent-new-conn-heading")).strong());
        ui.horizontal(|ui| {
            let hint = label(lang, "ui-agent-new-conn-protocol-hint");
            for p in PROTOCOLS {
                if ui
                    .selectable_label(f.protocol == p, protocol_name(p))
                    .on_hover_text(hint.as_ref())
                    .clicked()
                {
                    send(out, AgentMsg::Form(FormEdit::Protocol(p)));
                }
            }
        });
        let name_label = label(lang, "ui-agent-new-conn-name");
        let name_hint = label(lang, "ui-agent-new-conn-name-hint");
        let addr_label = label(lang, "ui-agent-new-conn-address");
        let model_label = label(lang, "ui-agent-new-conn-model");
        let model_hint = label(lang, "ui-agent-new-conn-model-hint");
        for (lbl, value, hint, make) in [
            (
                name_label.as_ref(),
                &f.name,
                name_hint.as_ref(),
                FormEdit::Name as fn(String) -> FormEdit,
            ),
            (addr_label.as_ref(), &f.base_url, "", FormEdit::BaseUrl),
            (
                model_label.as_ref(),
                &f.model,
                model_hint.as_ref(),
                FormEdit::Model,
            ),
        ] {
            if let Some(t) = text_field(ui, lbl, value, hint, 1) {
                send(out, AgentMsg::Form(make(t)));
            }
        }
        suggested_models(lang, f, ui, out);
        let name = ui.label(label(lang, "ui-agent-new-conn-api-key"));
        let mut key = f.key.clone();
        let edit = egui::TextEdit::singleline(&mut key)
            .password(true)
            .desired_width(f32::INFINITY);
        if ui.add(edit).labelled_by(name.id).changed() {
            send(out, AgentMsg::Form(FormEdit::Key(key)));
        }
        ui.add_space(4.0);
        if kit::primary_button(ui, &label(lang, "ui-agent-new-conn-add"))
            .on_hover_text(label(lang, "ui-agent-new-conn-add-hint").into_owned())
            .clicked()
        {
            send(out, AgentMsg::AddConnection);
        }
    });
}
