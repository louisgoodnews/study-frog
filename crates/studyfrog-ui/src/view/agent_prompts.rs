//! The Prompts tab: ready-made instructions for an AI, to copy or save, that make it produce files StudyFrog imports.
use crate::msg::MsgVault;

use eframe::egui::{self, RichText};
use studyfrog_service::prompts::{Prompt, PromptSource, prompt_with};
use studyfrog_service::prompts_meta::{CATEGORIES, category_name};

use crate::msg::Msg;
use crate::prompts_ui::{PromptsMsg, PromptsView, pick_refs, visible_prompts};
use crate::theme::palette_of;
use crate::view::kit;
use crate::view::widgets::text_field;

mod entry;
use entry::entry;

/// Pushes a prompts message onto the output.
fn send(out: &mut Vec<Msg>, m: PromptsMsg) {
    out.push(Msg::Prompts(m));
}

/// The category pills: all, then one per category.
fn category_pills(view: &PromptsView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        if ui
            .selectable_label(view.category.is_none(), "All")
            .on_hover_text("Shows the prompts of every category.")
            .clicked()
        {
            send(out, PromptsMsg::Category(None));
        }
        for category in CATEGORIES {
            let here = view.category == Some(category);
            if ui
                .selectable_label(here, category_name(category))
                .on_hover_text("Shows the prompts of this category.")
                .clicked()
            {
                send(out, PromptsMsg::Category(Some(category)));
            }
        }
    });
}

/// Returns the prompt as it is shown, with the options picked in the view applied.
fn shown(source: &PromptSource, view: &PromptsView) -> Prompt {
    prompt_with(source, &pick_refs(&view.picks))
}

/// What the Assistant's Prompts tab shows now that the prompts have a screen of their own.
pub fn moved_link(ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label("The prompts have their own screen now: copy, save or run them there.");
    if ui
        .button("Open Prompts")
        .on_hover_text("Opens the prompts screen.")
        .clicked()
    {
        out.push(Msg::Vault(MsgVault::Navigate(
            crate::state::Screen::Prompts,
        )));
    }
}

/// The tab.
pub fn prompts_tab(state: &crate::state::State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (weak, view) = (palette_of(ui).text_weak, &state.prompts_view);
    kit::reading(ui, |ui| {
        ui.label(RichText::new("Prompts for any AI chat. Copy one, attach your file (notes, code, data or text from a PDF) and paste the answer into a file ending in .csv; then import it. No connection to an assistant is needed.").color(weak));
    });
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        category_pills(view, ui, out);
        if let Some(query) = text_field(
            ui,
            "Search prompts",
            &view.query,
            "Search by title, category or what it is for",
            1,
        ) {
            send(out, PromptsMsg::Query(query));
        }
        if ui
            .button("Save all prompts to a folder…")
            .on_hover_text("Saves every prompt as a file in a folder you choose.")
            .clicked()
        {
            send(out, PromptsMsg::SaveAll);
        }
    });
    ui.add_space(8.0);
    let list = visible_prompts(view);
    if list.is_empty() {
        ui.label(RichText::new("No prompt matches.").color(weak));
    }
    for source in list {
        entry(&shown(source, view), view, ui, out);
        ui.add_space(8.0);
    }
    crate::view::agent_prompt_run::run(state, ui, out);
}
