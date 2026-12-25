use super::*;
use crate::model::ui_language::{LangState, label};

/// The height of the assistant headline, in points.
pub(in super::super) const HEADLINE_HEIGHT: f32 = 64.0;

/// Pushes an assistant message onto the output.
pub(in super::super) fn send(out: &mut Vec<Msg>, m: AgentMsg) {
    out.push(Msg::Agent(m));
}

/// The whole screen.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let _timer = studyfrog_debugging::timed("ui", "assistant draw");
    studyfrog_logging::debug!("assistant shown");
    let a = &state.agent;
    egui::ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            headline(&state.lang, ui);
            ui.add_space(8.0);
            tab_bar(state, ui, out);
            if let Some(e) = &a.error {
                ui.colored_label(ui.visuals().error_fg_color, e);
            }
            ui.add_space(8.0);
            kit::column(ui, 860.0, |ui| {
                crate::view::agent_servers::approval(state, ui, out)
            });
            kit::column(ui, 860.0, |ui| match a.tab {
                AgentTab::Chat => crate::view::agent_chat::draw(state, ui, out),
                AgentTab::Connections => connections(state, ui, out),
                AgentTab::Wiki => agent_wiki::wiki(state, ui, out),
                AgentTab::Exam => crate::view::agent_exam::exam(state, ui, out),
                AgentTab::Progress => crate::view::agent_progress::draw(state, ui, out),
                AgentTab::Prompts => crate::view::agent_prompts::moved_link(&state.lang, ui, out),
            });
        });
}

/// The screen title on the gradient panel (EPIC-070).
pub(in super::super) fn headline(lang: &LangState, ui: &mut egui::Ui) {
    gradient_panel::panel(ui, HEADLINE_HEIGHT, |ui, s| {
        ui.label(
            RichText::new(label(lang, "ui-agent-headline"))
                .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                .strong()
                .color(s.gradient_text),
        );
    });
}

/// The five parts of the screen as buttons on the rail; the selected one carries the rail highlight.
pub(in super::super) fn tab_bar(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let current = &state.agent.tab;
    let lang = &state.lang;
    let p = palette_of(ui);
    let s = style_of(&p);
    ui.horizontal(|ui| {
        for (tab, key) in [
            (AgentTab::Chat, "ui-agent-tab-chat"),
            (AgentTab::Connections, "ui-agent-tab-connections"),
            (AgentTab::Wiki, "ui-agent-tab-wiki"),
            (AgentTab::Exam, "ui-agent-tab-exam"),
            (AgentTab::Progress, "ui-agent-tab-progress"),
            (AgentTab::Prompts, "ui-agent-tab-prompts"),
        ] {
            let selected = *current == tab;
            let text = if selected { p.accent } else { p.text };
            let fill = if selected { s.rail_active } else { s.rail };
            let button = egui::Button::new(RichText::new(label(lang, key)).color(text)).fill(fill);
            if ui
                .add(button)
                .on_hover_text(label(lang, "ui-agent-tab-hint").into_owned())
                .clicked()
            {
                send(out, AgentMsg::Tab(tab));
            }
        }
    });
}
