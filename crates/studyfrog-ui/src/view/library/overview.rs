//! The overview of all stacks: the headline panel, the stack cards, the inbox count and any problems.

use eframe::egui::{self, RichText};
use studyfrog_store::overview::VaultOverview;

use crate::msg::Msg;
use crate::state::State;
use crate::view::gradient_panel;

use super::cards::stack_cards;

/// The height of the "All stacks" headline panel (EPIC-070, STORY-0216).
const OVERVIEW_HEIGHT: f32 = 110.0;

/// Title, counts and a grid of stack cards; any problems below it.
pub(super) fn overview(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let Some(vault) = &state.vault else { return };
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
                RichText::new("All stacks")
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong()
                    .color(s.gradient_text),
            );
            ui.label(
                RichText::new(format!("{} stacks, {items} items", o.stacks.len()))
                    .color(s.gradient_text),
            );
        });
        ui.add_space(8.0);
        if o.stacks.is_empty() {
            ui.label(
                "No stacks yet. Use Create, or add a folder with a _stack.md file to the vault.",
            );
        }
        stack_cards(o, vault.settings.scheduler, ui, out);
        if o.inbox_items > 0 {
            ui.add_space(6.0);
            ui.label(format!("Inbox: {} items outside any stack", o.inbox_items));
        }
        problems(o, ui);
    });
}

/// The vault problems, listed under a collapsing header that names how many there are.
fn problems(o: &VaultOverview, ui: &mut egui::Ui) {
    if o.problems.is_empty() {
        return;
    }
    ui.add_space(8.0);
    ui.collapsing(format!("Problems ({})", o.problems.len()), |ui| {
        for p in &o.problems {
            ui.label(format!("{}: {}", p.path, p.message));
        }
    });
}
