//! The two lists of the Leeches tab, and the check that picks the rows of one stack.

use super::*;
use crate::view::reports::i18n::ui_text;

/// The two lists, for whatever rows the caller chose.
pub fn lists(leeches: &[&LeechRow], pairs: &[&PairRow], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    kit::section(ui, &ui_text("reports-leeches-heading"));
    ui.weak(ui_text("reports-leeches-desc"));
    if leeches.is_empty() {
        ui.label(ui_text("reports-leeches-none"));
    }
    for r in leeches {
        leech_row(r, ui, out);
    }
    kit::section(ui, &ui_text("reports-pairs-heading"));
    ui.weak(ui_text("reports-pairs-desc"));
    if pairs.is_empty() {
        ui.label(ui_text("reports-pairs-none"));
    }
    for p in pairs {
        pair_row(p, ui, out);
    }
}

/// Whether `folder` is the stack at `stack` or inside it.
pub fn in_stack(folder: &str, stack: &str) -> bool {
    folder == stack || folder.starts_with(&format!("{stack}/"))
}
