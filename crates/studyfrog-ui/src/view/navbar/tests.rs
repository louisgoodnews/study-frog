//! Regression test (GAP-014): no two controls of the top bar overlap, and each stays inside the window, at 800 px.

use eframe::egui::{self, Rect, Role};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};

use crate::state::State;

/// The window width the bar must fit in, in points.
const WIDTH: f32 = 800.0;
/// The window height used by the harness, in points.
const HEIGHT: f32 = 900.0;
/// Overlap below this many points on either axis is touching, not overlapping.
const SLACK: f32 = 0.5;

/// A signed-in state with a vault, so the search, Create and Import controls are drawn.
fn signed_in() -> State {
    let dir = std::env::temp_dir().join("studyfrog-navbar-800");
    State {
        vault: Some(studyfrog_service::session::VaultInfo {
            root: dir.display().to_string(),
            name: "StudyFrog".into(),
            overview: studyfrog_store::overview::VaultOverview::default(),
            settings: studyfrog_core::settings::vault_settings_default(),
            settings_error: None,
        }),
        ..State::default()
    }
}

/// Whether two rectangles share area, ignoring a touching edge.
fn overlaps(a: Rect, b: Rect) -> bool {
    a.right() - b.left() > SLACK
        && b.right() - a.left() > SLACK
        && a.bottom() - b.top() > SLACK
        && b.bottom() - a.top() > SLACK
}

/// The top bar at 800 px: its buttons, search field, labels, and each one's rectangle.
fn controls(h: &Harness<'_>) -> Vec<(String, Rect)> {
    let mut out = Vec::new();
    for role in [Role::Button, Role::TextInput, Role::Label] {
        for node in h.query_all_by_role(role) {
            let rect = node.rect();
            if rect.width() <= 0.0 || rect.height() <= 0.0 {
                continue;
            }
            let name = node.accesskit_node().label().unwrap_or_default();
            out.push((format!("{role:?} {name}"), rect));
        }
    }
    out
}

/// No two top-bar controls overlap, and none is pushed past the right edge of the 800 px window.
#[test]
fn top_bar_controls_do_not_overlap_at_800_px() {
    let state = signed_in();
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(WIDTH, HEIGHT))
        .build_ui(move |ui| {
            let mut out = Vec::new();
            super::draw(&state, ui, &mut out);
        });
    h.run();
    let found = controls(&h);
    assert!(
        found.len() >= 5,
        "expected the bar's controls, found {}",
        found.len()
    );
    for (i, (name_a, a)) in found.iter().enumerate() {
        assert!(
            a.right() <= WIDTH + SLACK,
            "{name_a} ends at x={} past the {WIDTH} px window",
            a.right()
        );
        for (name_b, b) in &found[i + 1..] {
            assert!(
                !overlaps(*a, *b),
                "{name_a} at {a:?} overlaps {name_b} at {b:?}"
            );
        }
    }
}
