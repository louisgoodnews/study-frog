#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Achievements from a real vault's history.

mod achievements_common;

use achievements_common::*;

use studyfrog_core::review::Rating;
use studyfrog_core::time::UnixMs;
use studyfrog_service::achievements::check_achievements;
use studyfrog_service::session::open_vault;

#[test]
fn history_unlocks_achievements_once_with_global_and_stack_progress() {
    let d = vault(
        "unlock",
        Some(
            "[[achievement]]\nid = \"easy-2\"\ntitle = \"Two easy\"\nscope = \"global\"\nmetric = \"easy_ratings\"\nthreshold = 2\n\n[[achievement]]\nid = \"deck-2\"\ntitle = \"Both cards\"\nscope = \"stack\"\nmetric = \"items_learned\"\nthreshold = 2\n\n[[achievement]]\nid = \"run\"\ntitle = \"A run\"\nscope = \"global\"\nmetric = \"runs_finished\"\nthreshold = 1\n",
        ),
    );
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let now = UnixMs(T0 + 2 * DAY);

    let before = check_achievements(&mut s, now, 0).unwrap();
    assert!(
        before.new.is_empty() && before.entries.len() == 3,
        "{before:?}"
    );
    assert_eq!(before.rules_error, None);

    review(&s, 10, Rating::Easy, 0);
    review(&s, 11, Rating::Easy, 1);
    s.conn
        .execute(
            "INSERT INTO run (uid, mode, state) VALUES ('R1', 'flip', 'finished')",
            [],
        )
        .unwrap();

    let report = check_achievements(&mut s, now, 0).unwrap();
    let titles: Vec<&str> = report.new.iter().map(|e| e.title.as_str()).collect();
    assert_eq!(titles, ["Two easy", "Both cards", "A run"]);
    let deck = report.entries.iter().find(|e| e.rule == "deck-2").unwrap();
    assert_eq!(
        (deck.stack.as_deref(), deck.value, deck.unlocked),
        (Some("Deck"), 2, Some(now))
    );

    let again = check_achievements(&mut s, UnixMs(T0 + 5 * DAY), 0).unwrap();
    assert!(again.new.is_empty(), "an unlock happens once");
    assert_eq!(
        again
            .entries
            .iter()
            .find(|e| e.rule == "run")
            .unwrap()
            .unlocked,
        Some(now),
        "and keeps its time"
    );
}

#[test]
fn without_a_file_the_built_in_set_is_used_and_a_broken_file_is_reported() {
    let d = vault("default", None);
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let r = check_achievements(&mut s, UnixMs(T0), 0).unwrap();
    assert!(r.entries.iter().any(|e| e.rule == "first-run") && r.rules_error.is_none());

    let d = vault(
        "broken",
        Some(
            "[[achievement]]\nid = \"x\"\ntitle = \"X\"\nscope = \"galaxy\"\nmetric = \"streak_days\"\nthreshold = 1\n",
        ),
    );
    let (mut s, _) = open_vault(d.0.to_str().unwrap()).unwrap();
    let r = check_achievements(&mut s, UnixMs(T0), 0).unwrap();
    assert!(
        r.rules_error
            .unwrap()
            .contains("achievements.toml is not used")
    );
    assert!(
        r.entries.iter().any(|e| e.rule == "first-run"),
        "falls back to the built-in set"
    );
}
