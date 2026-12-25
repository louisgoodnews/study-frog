#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Prompts screen's search card spans the row, not a centred 860 px column (TASK-0330, DEC-0063).

use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use studyfrog_ui::model::Model;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::theme_apply;
use studyfrog_ui::theme_space::rhythm_of;
use studyfrog_ui::view::prompts_screen;

/// The old centred column of the screen (`kit::column(ui, 860.0, …)`): the search card must outgrow it.
const OLD_COLUMN: f32 = 860.0;

/// What the screen was drawn in, read in one headless frame: the row's width, the scroll bar's reserved width and the
/// card's inner padding.
type Measured = [f32; 3];

/// The search field's width on the Prompts screen in a window `width` points wide, and the measured row. The screen is
/// drawn through its own `draw`, as the other spanning tests draw their screens' frames.
fn measure(width: f32) -> (f32, Measured) {
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(width, 720.0))
        .build_ui_state(
            |ui, (model, measured): &mut (Model, Measured)| {
                theme_apply::sync(ui.ctx(), &model.state.app.appearance);
                let row = ui.available_width();
                let bar = ui
                    .ctx()
                    .global_style()
                    .spacing
                    .scroll
                    .floating_allocated_width;
                let pad = rhythm_of(ui).card;
                let mut out: Vec<Msg> = Vec::new();
                prompts_screen::draw(&model.state, ui, &mut out);
                *measured = [row, bar, pad];
            },
            (Model::default(), [0.0; 3]),
        );
    h.run();
    let measured = h.state().1;
    let field = h
        .query_all_by_role(Role::TextInput)
        .find(|n| n.accesskit_node().label().as_deref() == Some("Search prompts"))
        .expect("the search field, labelled \"Search prompts\"");
    (field.rect().width(), measured)
}

#[test]
fn the_search_card_spans_the_row_as_the_window_grows() {
    for width in [1200.0, 1600.0] {
        let (field, [row, bar, pad]) = measure(width);
        // The scroll content is the row less the bar's reserved width; the card's padding is on both sides of the field.
        let expected = row - bar - 2.0 * pad;
        assert!(
            (field - expected).abs() <= 2.0,
            "at {width} px the search field is {field} wide; the row {row} less the bar {bar} and the card \
             padding {pad} on each side gives {expected}"
        );
        if width > 1400.0 {
            assert!(
                field > OLD_COLUMN,
                "at {width} px the search field is {field} wide, not wider than the old {OLD_COLUMN} px column"
            );
        }
    }
}

/// The intro prose keeps the reading measure (not full row width) while the search card spans the row (TASK-0330,
/// DEC-0063).
#[test]
fn the_intro_line_stays_within_the_reading_measure_at_wide_widths() {
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(1600.0, 720.0))
        .build_ui_state(
            |ui, model: &mut Model| {
                theme_apply::sync(ui.ctx(), &model.state.app.appearance);
                let mut out: Vec<Msg> = Vec::new();
                prompts_screen::draw(&model.state, ui, &mut out);
            },
            Model::default(),
        );
    h.run();
    let intro = h
        .query_by_label("Prompts for any AI chat. Copy one, attach your file (notes, code, data or text from a PDF) and paste the answer into a file ending in .csv; then import it. No connection to an assistant is needed.")
        .expect("the intro line on the Prompts screen");
    assert!(
        intro.rect().width() <= OLD_COLUMN,
        "intro prose should stay within the reading measure, got {} px",
        intro.rect().width()
    );
}
