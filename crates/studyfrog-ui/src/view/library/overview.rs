//! The overview of all stacks: the headline panel, the stack cards, the inbox count and any problems.

use eframe::egui::{self, RichText};
use studyfrog_store::overview::VaultOverview;

use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::state::State;
use crate::view::gradient_panel;

use super::cards::stack_cards;

/// The height of the "All stacks" headline panel (EPIC-070, STORY-0216).
const OVERVIEW_HEIGHT: f32 = 110.0;

/// Title, counts and a grid of stack cards; any problems below it.
pub(super) fn overview(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(vault) = &state.vault else { return };
    let lang = &state.lang;
    let o = &vault.overview;
    let items: usize = o
        .stacks
        .iter()
        .map(|s| s.notes + s.cards + s.questions)
        .sum::<usize>()
        + o.inbox_items;
    egui::ScrollArea::vertical().show(ui, |ui| {
        gradient_panel::panel(ui, OVERVIEW_HEIGHT, |ui, s| {
            ui.label(
                RichText::new(label(lang, "library-overview-title").into_owned())
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong()
                    .color(s.gradient_text),
            );
            let stacks_count = o.stacks.len().to_string();
            let items_count = items.to_string();
            ui.label(
                RichText::new(label_args(
                    lang,
                    "library-overview-counts",
                    &[("stacks", &stacks_count), ("items", &items_count)],
                ))
                .color(s.gradient_text),
            );
        });
        ui.add_space(8.0);
        if o.stacks.is_empty() {
            ui.label(label(lang, "library-overview-empty").into_owned());
        }
        stack_cards(lang, o, vault.settings.scheduler, ui, out);
        if o.inbox_items > 0 {
            ui.add_space(6.0);
            let count = o.inbox_items.to_string();
            ui.label(label_args(
                lang,
                "library-overview-inbox",
                &[("count", &count)],
            ));
        }
        problems(lang, o, ui);
    });
}

/// The vault problems, listed under a collapsing header that names how many there are.
fn problems(lang: &LangState, o: &VaultOverview, ui: &mut egui::Ui) {
    if o.problems.is_empty() {
        return;
    }
    ui.add_space(8.0);
    let count = o.problems.len().to_string();
    ui.collapsing(
        label_args(lang, "library-overview-problems", &[("count", &count)]),
        |ui| {
            for p in &o.problems {
                ui.label(format!("{}: {}", p.path, p.message));
            }
        },
    );
}
