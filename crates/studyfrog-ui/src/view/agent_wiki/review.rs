use super::*;
use crate::model::ui_language::{LangState, label as tr, label_args as tr_args};

/// Draws the review of an assistant proposal: its summary, the rejected notes, and each change with a checkbox to accept it.
pub(in super::super) fn review(
    lang: &LangState,
    r: &crate::agent_types::Reviewing,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let weak = palette_of(ui).text_weak;
    kit::section(ui, &tr(lang, "ui-agent-wiki-proposal"));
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
            let chk = tr_args(
                lang,
                "ui-agent-wiki-accept",
                &[("n", &(i + 1).to_string()), ("title", &title)],
            );
            if ui.checkbox(&mut on, chk).changed() {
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
        if kit::primary_button(ui, &tr(lang, "ui-agent-wiki-apply"))
            .on_hover_text(tr(lang, "ui-agent-wiki-apply-hint").into_owned())
            .clicked()
        {
            send(out, AgentMsg::ApplyProposal);
        }
        if ui
            .button(tr(lang, "ui-agent-wiki-discard").into_owned())
            .on_hover_text(tr(lang, "ui-agent-wiki-discard-hint").into_owned())
            .clicked()
        {
            send(out, AgentMsg::Discard);
        }
    });
}

/// The PDF pages chosen as extra reading, with a way to drop them.
pub(in super::super) fn pdf_scope(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some((path, first, last)) = &state.agent.pdf_pages else {
        return;
    };
    let lang = &state.lang;
    ui.horizontal(|ui| {
        let pages = if first == last {
            tr_args(
                lang,
                "ui-agent-wiki-pdf-page",
                &[("page", &(first + 1).to_string())],
            )
        } else {
            tr_args(
                lang,
                "ui-agent-wiki-pdf-pages",
                &[
                    ("first", &(first + 1).to_string()),
                    ("last", &(last + 1).to_string()),
                ],
            )
        };
        ui.label(tr_args(
            lang,
            "ui-agent-wiki-pdf-reading",
            &[("path", path), ("pages", &pages)],
        ));
        if ui
            .small_button(tr(lang, "ui-agent-wiki-pdf-stop").into_owned())
            .on_hover_text(tr(lang, "ui-agent-wiki-pdf-stop-hint").into_owned())
            .clicked()
        {
            send(out, AgentMsg::ClearPdfPages);
        }
    });
}

/// Whether the user's help pages are read too, and the way to the help screen.
pub(in super::super) fn help_scope(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let lang = &state.lang;
    ui.horizontal_wrapped(|ui| {
        let n = state.help.user.len();
        let mut on = state.agent.help_pages;
        let lbl = tr_args(
            lang,
            "ui-agent-wiki-help-read",
            &[("count", &n.to_string())],
        );
        if ui.checkbox(&mut on, lbl).changed() {
            send(out, AgentMsg::UseHelpPages(on));
        }
        if ui
            .link(tr(lang, "ui-agent-wiki-help-open").into_owned())
            .on_hover_text(tr(lang, "ui-agent-wiki-help-open-hint").into_owned())
            .clicked()
        {
            out.push(Msg::Vault(MsgVault::Navigate(crate::state::Screen::Help)));
        }
    });
}
