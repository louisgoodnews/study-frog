use super::*;
use crate::model::ui_language::{LangState, label as tr, label_args as tr_args};

/// Pushes an assistant message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: AgentMsg) {
    out.push(Msg::Agent(m));
}

/// Which model is in use, and the stacks it may read.
pub(in super::super) fn scope(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (a, lang, weak) = (&state.agent, &state.lang, palette_of(ui).text_weak);
    match selected_provider(a) {
        Some(p) => {
            let using = tr_args(
                lang,
                "ui-agent-wiki-using",
                &[("name", &p.name), ("model", &p.model)],
            );
            ui.label(RichText::new(using).color(weak));
        }
        None => {
            ui.colored_label(
                ui.visuals().error_fg_color,
                tr(lang, "ui-agent-wiki-no-conn"),
            );
        }
    }
    ui.label(tr(lang, "ui-agent-wiki-stacks"));
    if let Some(v) = &state.vault {
        for s in &v.overview.stacks {
            let mut on = a.folders.contains(&s.folder);
            let lbl = tr_args(lang, "ui-agent-wiki-stack", &[("title", &s.title)]);
            if ui.checkbox(&mut on, lbl).changed() {
                send(out, AgentMsg::Folder(s.folder.clone(), on));
            }
        }
    }
}

/// Draws a spinner with a waiting note while the assistant is busy.
pub(in super::super) fn busy(lang: &LangState, a: &AgentState, ui: &mut egui::Ui) {
    if a.busy {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(tr(lang, "ui-agent-wiki-waiting"));
        });
    }
}

/// Work the vault: choose stacks, say what to do, review the proposal.
pub fn wiki(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (a, lang) = (&state.agent, &state.lang);
    scope(state, ui, out);
    pdf_scope(state, ui, out);
    help_scope(state, ui, out);
    let instr = tr(lang, "ui-agent-wiki-instruction");
    if let Some(t) = text_field(ui, &instr, &a.instruction, "", 3) {
        send(out, AgentMsg::Instruction(t));
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                !a.busy,
                egui::Button::new(tr(lang, "ui-agent-wiki-ask").into_owned()),
            )
            .on_hover_text(tr(lang, "ui-agent-wiki-ask-hint").into_owned())
            .clicked()
        {
            send(out, AgentMsg::PrepareWiki);
        }
        busy(lang, a, ui);
    });
    if let Some(p) = &a.pending {
        pending(state, p, ui, out);
    }
    if let Some(r) = &a.reviewing {
        review(lang, r, ui, out);
    }
    crate::view::agent_staged::staged(state, ui, out);
    if let Some(done) = &a.applied {
        ui.label(tr_args(
            lang,
            "ui-agent-wiki-applied",
            &[
                ("created", &done.created.to_string()),
                ("updated", &done.updated.to_string()),
            ],
        ));
        for f in &done.failed {
            ui.colored_label(ui.visuals().error_fg_color, f);
        }
    }
}

/// Draws the consent card before any text leaves the computer: how many items and characters go to which host, the text itself, and the Send button.
pub(in super::super) fn pending(state: &State, p: &Pending, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    let (items, chars, left_out) = (p.items.len(), p.chars, p.left_out);
    let host = selected_provider(&state.agent).map_or_else(String::new, |p| {
        if is_local(&p) {
            tr(lang, "ui-agent-wiki-this-computer").into_owned()
        } else {
            host_of(&p.base_url).to_owned()
        }
    });
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        let (items_s, chars_s) = (items.to_string(), chars.to_string());
        let args = [
            ("items", items_s.as_str()),
            ("chars", &chars_s),
            ("host", &host),
        ];
        ui.label(RichText::new(tr_args(lang, "ui-agent-wiki-send-summary", &args)).strong());
        if left_out > 0 {
            ui.label(tr_args(
                lang,
                "ui-agent-wiki-left-out",
                &[("count", &left_out.to_string())],
            ));
        }
        let show_lbl = tr(lang, "ui-agent-prompt-show-outgoing").into_owned();
        egui::CollapsingHeader::new(show_lbl).show(ui, |ui| {
            for i in &p.items {
                ui.strong(&i.title);
                ui.label(&i.text);
            }
        });
        ui.horizontal(|ui| {
            if kit::primary_button(ui, &tr(lang, "ui-agent-chat-send"))
                .on_hover_text(tr(lang, "ui-agent-chat-send-hint").into_owned())
                .clicked()
            {
                send(out, AgentMsg::SendWiki);
            }
            if ui
                .button(tr(lang, "common-cancel").into_owned())
                .on_hover_text(tr(lang, "ui-agent-wiki-cancel-hint").into_owned())
                .clicked()
            {
                send(out, AgentMsg::Discard);
            }
        });
    });
}
