#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Home tour sentence stays at the reading measure (TASK-0333, DEC-0063).
use eframe::egui::{accesskit::Role, vec2};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use studyfrog_core::civil::date_new;
use studyfrog_service::home::HomeSummary;
use studyfrog_ui::home_ui::HomeMsg;
use studyfrog_ui::model::{apply, frame};
use studyfrog_ui::msg::{Msg, MsgVault};
use studyfrog_ui::state::Screen;

mod common;

use common::views::{App, open_model};

const DAY: i64 = 86_400_000;
/// The reading measure is about 780 points at most (`kit::READING_WIDTH`); the sentence must not be wider.
const READING_MAX: f32 = 780.0;
const INTRO: &str =
    "A short tour: a stack, a card, a rehearsal and the calendar. It stays in Help.";

fn empty_summary() -> HomeSummary {
    HomeSummary {
        now_ms: 10 * DAY,
        today: date_new(2026, 10, 30).unwrap(),
        hour: 9,
        ready_today: 0,
        due_now: 0,
        new_items: 0,
        reviews_today: 0,
        streak_days: 0,
        stacks: Vec::new(),
        attention: Vec::new(),
        recent_items: Vec::new(),
        recent_runs: Vec::new(),
        due_items: Vec::new(),
        upcoming: Vec::new(),
        sessions_today: Vec::new(),
    }
}

/// Home with the tour still offered, drawn once in a window `width` points wide.
fn home_at(width: f32) -> Harness<'static, App> {
    let mut m = open_model();
    m.state.app.tutorial_offered = false;
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Home)));
    apply(
        &mut m,
        Msg::Home(HomeMsg::Loaded(Ok(Box::new(empty_summary())))),
    );
    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(vec2(width, 900.0))
        .build_ui_state(
            |ui, (model, effects): &mut App| effects.extend(frame(model, ui)),
            (m, Vec::new()),
        );
    h.run();
    h
}

#[test]
fn the_sentence_stays_at_the_reading_measure() {
    let h = home_at(1600.0);
    let intro = h
        .query_all_by_role(Role::Label)
        .find(|n| {
            n.accesskit_node()
                .label()
                .or_else(|| n.accesskit_node().value())
                == Some(INTRO.to_string())
        })
        .expect("the tour sentence is on Home");
    let width = intro.rect().width();
    assert!(
        width <= READING_MAX + 1.0,
        "the tour sentence is {width} px wide, past the reading measure"
    );
}

#[test]
fn the_sentence_starts_at_the_title_not_in_the_middle() {
    let h = home_at(1600.0);
    let left_of = |text: &str| {
        h.query_all_by_role(Role::Label)
            .find(|n| {
                n.accesskit_node()
                    .label()
                    .or_else(|| n.accesskit_node().value())
                    == Some(text.to_string())
            })
            .unwrap_or_else(|| panic!("{text} is on Home"))
            .rect()
            .min
            .x
    };
    let title = left_of("New here? Take the first steps");
    let intro = left_of(INTRO);
    assert!(
        (intro - title).abs() <= 1.0,
        "the tour sentence starts {} px right of the title",
        intro - title
    );
}
