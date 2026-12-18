use super::*;

/// Pushes an assistant message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: AgentMsg) {
    out.push(Msg::Agent(m));
}

/// Which model is in use, and the stacks it may read.
pub(in super::super) fn scope(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let a = &state.agent;
    let weak = palette_of(ui).text_weak;
    match selected_provider(a) {
        Some(p) => ui.label(RichText::new(format!("Using {} ({})", p.name, p.model)).color(weak)),
        None => ui.colored_label(
            ui.visuals().error_fg_color,
            "No connection chosen: add one on the Connections tab.",
        ),
    };
    ui.label("Stacks the assistant may read");
    if let Some(v) = &state.vault {
        for s in &v.overview.stacks {
            let mut on = a.folders.contains(&s.folder);
            if ui
                .checkbox(&mut on, format!("Stack: {}", s.title))
                .changed()
            {
                send(out, AgentMsg::Folder(s.folder.clone(), on));
            }
        }
    }
}

/// Draws a spinner with a waiting note while the assistant is busy.
pub(in super::super) fn busy(a: &AgentState, ui: &mut egui::Ui) {
    if a.busy {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label("Waiting for the model…");
        });
    }
}

/// Work the vault: choose stacks, say what to do, review the proposal.
pub fn wiki(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let a = &state.agent;
    scope(state, ui, out);
    pdf_scope(state, ui, out);
    help_scope(state, ui, out);
    if let Some(t) = text_field(ui, "What should the assistant do?", &a.instruction, "", 3) {
        send(out, AgentMsg::Instruction(t));
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(!a.busy, egui::Button::new("Ask the assistant"))
            .on_hover_text("Asks the assistant about this.")
            .clicked()
        {
            send(out, AgentMsg::PrepareWiki);
        }
        busy(a, ui);
    });
    if let Some(p) = &a.pending {
        pending(state, p, ui, out);
    }
    if let Some(r) = &a.reviewing {
        review(r, ui, out);
    }
    crate::view::agent_staged::staged(state, ui, out);
    if let Some(done) = &a.applied {
        ui.label(format!(
            "Applied: {} created, {} updated.",
            done.created, done.updated
        ));
        for f in &done.failed {
            ui.colored_label(ui.visuals().error_fg_color, f);
        }
    }
}

/// Draws the consent card before any text leaves the computer: how many items and characters go to which host, the text itself, and the Send button.
pub(in super::super) fn pending(state: &State, p: &Pending, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (items, chars, left_out) = (p.items.len(), p.chars, p.left_out);
    let host = selected_provider(&state.agent).map_or_else(String::new, |p| {
        if is_local(&p) {
            "this computer".to_owned()
        } else {
            host_of(&p.base_url).to_owned()
        }
    });
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(
            RichText::new(format!(
                "This sends the text of {items} items ({chars} characters) to {host}."
            ))
            .strong(),
        );
        if left_out > 0 {
            ui.label(format!(
                "{left_out} more items do not fit and are left out."
            ));
        }
        egui::CollapsingHeader::new("Show the text that will be sent").show(ui, |ui| {
            for i in &p.items {
                ui.strong(&i.title);
                ui.label(&i.text);
            }
        });
        ui.horizontal(|ui| {
            if kit::primary_button(ui, "Send")
                .on_hover_text("Sends the message to the assistant.")
                .clicked()
            {
                send(out, AgentMsg::SendWiki);
            }
            if ui
                .button("Cancel")
                .on_hover_text("Closes this without making the change.")
                .clicked()
            {
                send(out, AgentMsg::Discard);
            }
        });
    });
}
