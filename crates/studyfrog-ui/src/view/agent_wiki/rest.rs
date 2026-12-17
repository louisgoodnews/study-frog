use super::*;

/// Draws the consent card before any text leaves the computer: how many items and characters go to which host, the text itself, and the Send button.
pub(in crate::view::agent_wiki) fn pending(
    state: &State,
    p: &Pending,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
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

/// Draws the review of an assistant proposal: its summary, the rejected notes, and each change with a checkbox to accept it.
pub(in crate::view::agent_wiki) fn review(
    r: &crate::agent_types::Reviewing,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let weak = palette_of(ui).text_weak;
    kit::section(ui, "Proposal");
    if !r.proposal.summary.is_empty() {
        ui.label(&r.proposal.summary);
    }
    for why in &r.proposal.rejected {
        ui.label(RichText::new(why).color(weak));
    }
    for (i, c) in r.proposal.changes.iter().enumerate() {
        let (title, text) = crate::view::agent_describe::describe(c);
        crate::view::home_hero::card(ui, |ui| {
            ui.set_width(ui.available_width());
            let mut on = r.accepted.get(i).copied().unwrap_or(false);
            if ui
                .checkbox(&mut on, format!("Accept change {}: {title}", i + 1))
                .changed()
            {
                send(out, AgentMsg::Accept(i, on));
            }
            ui.add(
                egui::Label::new(
                    RichText::new(text.chars().take(600).collect::<String>())
                        .color(weak)
                        .small(),
                )
                .wrap(),
            );
        });
    }
    ui.horizontal(|ui| {
        if kit::primary_button(ui, "Apply accepted changes")
            .on_hover_text("Applies the changes you accepted.")
            .clicked()
        {
            send(out, AgentMsg::ApplyProposal);
        }
        if ui
            .button("Discard proposal")
            .on_hover_text("Throws away the proposed changes.")
            .clicked()
        {
            send(out, AgentMsg::Discard);
        }
    });
}

/// The PDF pages chosen as extra reading, with a way to drop them.
pub(in crate::view::agent_wiki) fn pdf_scope(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some((path, first, last)) = &state.agent.pdf_pages else {
        return;
    };
    ui.horizontal(|ui| {
        let pages = if first == last { format!("page {}", first + 1) } else { format!("pages {} to {}", first + 1, last + 1) };
        ui.label(format!("Also reading {path}, {pages}. The cards and questions it proposes keep a link to the page."));
        if ui.small_button("Stop reading it").on_hover_text("Stops reading the text aloud.").clicked() {
            send(out, AgentMsg::ClearPdfPages);
        }
    });
}

/// Whether the user's help pages are read too, and the way to the help screen.
pub(in crate::view::agent_wiki) fn help_scope(
    state: &State,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    ui.horizontal_wrapped(|ui| {
        let n = state.help.user.len();
        let mut on = state.agent.help_pages;
        let label = format!("Also read my help pages ({n})");
        if ui.checkbox(&mut on, label).changed() {
            send(out, AgentMsg::UseHelpPages(on));
        }
        if ui
            .link("Open help")
            .on_hover_text("Opens the help page about this.")
            .clicked()
        {
            out.push(Msg::Vault(MsgVault::Navigate(crate::state::Screen::Help)));
        }
    });
}
