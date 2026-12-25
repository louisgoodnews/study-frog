//! The Folders headline (EPIC-073, STORY-0233): the title and the counts on the gradient panel.

use eframe::egui::{self, RichText};

use crate::folders_tree::entries_from_vault;
use crate::folders_types::FolderEntry;
use crate::model::ui_language::{label, label_args, label_count_args};
use crate::state::State;
use crate::view::gradient_panel;

/// The height of the headline panel, in points.
const HEADLINE_HEIGHT: f32 = 64.0;

/// The title and the folder and file counts, on the gradient panel.
pub fn draw(state: &State, ui: &mut egui::Ui) {
    let (folders, files) = counts(state);
    gradient_panel::panel(ui, HEADLINE_HEIGHT, |ui, s| {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(label(&state.lang, "folders-headline-title").into_owned())
                    .size(crate::typo::size(ui, crate::typo::Tier::Heading))
                    .strong()
                    .color(s.gradient_text),
            );
            let folders_text =
                label_count_args(&state.lang, "folders-count-folders", "n", folders, &[]);
            let files_text = label_count_args(&state.lang, "folders-count-files", "n", files, &[]);
            let text = label_args(
                &state.lang,
                "folders-headline-counts",
                &[("folders", &folders_text), ("files", &files_text)],
            );
            ui.label(RichText::new(text).color(s.gradient_text));
        });
    });
}

/// The counts of folders and of other entries, from the same source the tree draws from.
fn counts(state: &State) -> (usize, usize) {
    if state.folders.entries.is_empty()
        && let Some(v) = &state.vault
    {
        return tally(&entries_from_vault(v, &state.library.items));
    }
    tally(&state.folders.entries)
}

/// Counts the folders and the other entries in a list, returning both counts.
fn tally(entries: &[FolderEntry]) -> (usize, usize) {
    let folders = entries.iter().filter(|e| e.is_folder).count();
    (folders, entries.len() - folders)
}
