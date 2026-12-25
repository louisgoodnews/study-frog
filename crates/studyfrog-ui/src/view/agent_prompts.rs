//! The Prompts tab: ready-made instructions for an AI, to copy or save, that make it produce files StudyFrog imports.
use crate::model::ui_language::{LangState, label};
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
fn category_pills(lang: &LangState, view: &PromptsView, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.horizontal_wrapped(|ui| {
        if ui
            .selectable_label(view.category.is_none(), label(lang, "ui-agent-prompts-all"))
            .on_hover_text(label(lang, "ui-agent-prompts-all-hint").into_owned())
            .clicked()
        {
            send(out, PromptsMsg::Category(None));
        }
        let cat_hint = label(lang, "ui-agent-prompts-category-hint");
        for category in CATEGORIES {
            let here = view.category == Some(category);
            if ui
                .selectable_label(here, category_name(category))
                .on_hover_text(cat_hint.as_ref())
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
pub fn moved_link(lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.label(label(lang, "ui-agent-prompts-moved"));
    if ui
        .button(label(lang, "ui-agent-prompts-open").into_owned())
        .on_hover_text(label(lang, "ui-agent-prompts-open-hint").into_owned())
        .clicked()
    {
        out.push(Msg::Vault(MsgVault::Navigate(
            crate::state::Screen::Prompts,
        )));
    }
}

/// The tab.
pub fn prompts_tab(state: &crate::state::State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let (weak, view, lang) = (palette_of(ui).text_weak, &state.prompts_view, &state.lang);
    kit::reading(ui, |ui| {
        ui.label(RichText::new(label(lang, "ui-agent-prompts-intro")).color(weak));
    });
    crate::view::home_hero::card(ui, |ui| {
        ui.set_width(ui.available_width());
        category_pills(lang, view, ui, out);
        let search_lbl = label(lang, "ui-agent-prompts-search");
        let search_hint = label(lang, "ui-agent-prompts-search-hint");
        if let Some(query) = text_field(ui, &search_lbl, &view.query, &search_hint, 1) {
            send(out, PromptsMsg::Query(query));
        }
        if ui
            .button(label(lang, "ui-agent-prompts-save-all").into_owned())
            .on_hover_text(label(lang, "ui-agent-prompts-save-all-hint").into_owned())
            .clicked()
        {
            send(out, PromptsMsg::SaveAll);
        }
    });
    ui.add_space(8.0);
    let list = visible_prompts(view);
    if list.is_empty() {
        ui.label(RichText::new(label(lang, "ui-agent-prompts-empty")).color(weak));
    }
    for source in list {
        entry(lang, &shown(source, view), view, ui, out);
        ui.add_space(8.0);
    }
    crate::view::agent_prompt_run::run(state, ui, out);
}
