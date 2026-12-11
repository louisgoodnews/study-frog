#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Prompts panels span the row and the prose stays at the reading measure (TASK-0330).

use eframe::egui::accesskit::Role;
use eframe::egui::vec2;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use studyfrog_ui::model::{apply, frame};
use studyfrog_ui::msg::{Msg, MsgVault};
use studyfrog_ui::state::Screen;

mod common;

use common::views::{App, open_model};

/// The intro sentence on the Prompts tab, as its label reads.
const INTRO: &str = "Prompts for any AI chat. Copy one, attach your file (notes, code, data or text from a PDF) and paste the answer into a file ending in .csv; then import it. No connection to an assistant is needed.";

/// The old centred column of the screen, which the panels no longer use.
const OLD_COLUMN: f32 = 860.0;

/// The measures in one headless frame of a window `width` points wide.
struct Measures {
    /// The left edge of the intro sentence, which sits at the row's left edge.
    row: f32,
    /// The width of the intro sentence, which wraps at the reading measure.
    intro_width: f32,
    /// The left edge of the search card's content (its first pill).
    search_card: f32,
    /// The left edge of the first prompt card's content (its title).
    prompt_card: f32,
    /// The width of the search field, which fills the search card.
    field_width: f32,
}

fn measure(width: f32) -> Measures {
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Prompts)));
    let mut h = Harness::builder()
        .with_size(vec2(width, 720.0))
        .build_ui_state(
            |ui, (model, effects): &mut App| effects.extend(frame(model, ui)),
            (m, Vec::new()),
        );
    h.run();
    let intro = h.get_by_label(INTRO).rect();
    Measures {
        row: intro.left(),
        intro_width: intro.width(),
        search_card: h.get_by_label("All").rect().left(),
        prompt_card: h
            .get_by_label("Create flashcards from a file")
            .rect()
            .left(),
        field_width: h
            .get_by_role_and_label(Role::TextInput, "Search prompts")
            .rect()
            .width(),
    }
}

#[test]
fn prompt_panels_start_at_the_row_edge_at_wide_widths() {
    let narrow = measure(1200.0);
    let wide = measure(1600.0);
    for (width, m) in [(1200.0, &narrow), (1600.0, &wide)] {
        let inset = m.search_card - m.row;
        assert!(
            (0.0..40.0).contains(&inset),
            "at {width} px the search card starts {inset} px in from the row's edge"
        );
        assert!(
            (m.prompt_card - m.search_card).abs() < 1.0,
            "at {width} px the prompt card starts at {}, not at the search card's {}",
            m.prompt_card,
            m.search_card
        );
    }
    assert!(
        ((narrow.search_card - narrow.row) - (wide.search_card - wide.row)).abs() < 1.0,
        "the inset from the row's edge must not depend on the window width"
    );
}

#[test]
fn the_search_field_spans_beyond_the_old_column_and_the_prose_stays_at_the_measure() {
    let wide = measure(1600.0);
    assert!(
        wide.field_width > OLD_COLUMN,
        "the search field is {} px wide, not wider than the old {OLD_COLUMN} px column",
        wide.field_width
    );
    assert!(
        wide.intro_width < 800.0,
        "the intro sentence runs {} px, past the reading measure",
        wide.intro_width
    );
}
