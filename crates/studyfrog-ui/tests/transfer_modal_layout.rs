#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The import dialog fits the smallest window the tests use (BUG-0072): its text is not clipped at the edge.

mod common;

use common::views::{App, open_model};
use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use studyfrog_ui::modal::Modal;
use studyfrog_ui::model::{Model, frame};
use studyfrog_ui::transfer_ui::Tab;

/// The width of the smallest window the layout tests use.
const WINDOW_W: f32 = 640.0;

#[test]
fn the_import_dialog_is_narrower_than_the_window_and_its_text_is_not_clipped() {
    let mut m: Model = open_model();
    m.state.modal = Some(Modal::Transfer);
    m.state.transfer.tab = Tab::Import;
    let mut harness = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(WINDOW_W, 420.0))
        .build_ui_state(
            |ui, (model, effects): &mut App| effects.extend(frame(model, ui)),
            (m, Vec::new()),
        );
    harness.run_steps(4);
    for label in ["Import and export", "Cancel", "Source"] {
        let r = harness.get_by_label(label).rect();
        assert!(
            r.min.x >= 0.0 && r.max.x <= WINDOW_W + 0.5,
            "{label} is clipped by the window edge: {r:?}"
        );
    }
}
