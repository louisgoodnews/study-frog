//! The two lists of the Leeches tab, and the check that picks the rows of one stack.

use super::*;

/// The two lists, for whatever rows the caller chose.
pub fn lists(leeches: &[&LeechRow], pairs: &[&PairRow], ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    kit::section(ui, "Leeches");
    ui.weak("Items that keep failing or eat time: at least 4 lapses, 3 hard or forgotten in a row, 3 times the stack's usual time, or 6 reviews and still under 7 days of stability.");
    if leeches.is_empty() {
        ui.label("No leeches.");
    }
    for r in leeches {
        leech_row(r, ui, out);
    }
    kit::section(ui, "Items that get confused");
    ui.weak("Pairs forgotten close together that look alike, share a tag or link to each other. Drill them side by side to tell them apart.");
    if pairs.is_empty() {
        ui.label("No pairs that get confused.");
    }
    for p in pairs {
        pair_row(p, ui, out);
    }
}

/// Whether `folder` is the stack at `stack` or inside it.
pub fn in_stack(folder: &str, stack: &str) -> bool {
    folder == stack || folder.starts_with(&format!("{stack}/"))
}
