#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Service loader tests for EPIC-080 `Encode` and EPIC-079 game pools.

use std::fs;
use std::path::PathBuf;

use studyfrog_core::time::UnixMs;
use studyfrog_rehearsal::blitz_gate::BlitzEligibility;
use studyfrog_rehearsal::encode_gate::ScaffoldKind;
use studyfrog_service::encode_items::load_encode_items;
use studyfrog_service::game_pool::{
    check_scope_blitz_eligibility, load_quiz_grid_cells, load_sequence_steps, load_survival_items,
};
use studyfrog_service::session::{VaultSession, open_vault};

struct TempDir {
    path: PathBuf,
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

fn make_vault(label: &str) -> (TempDir, VaultSession) {
    let path = std::env::temp_dir().join(format!("sf-phase2-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&path);
    fs::create_dir_all(path.join("bio")).unwrap();
    fs::write(
        path.join("bio/_stack.md"),
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: Biology\n---\n",
    )
    .unwrap();
    fs::write(
        path.join("bio/c1.md"),
        "---\nid: 0000000000000000000000000A\nkind: card\ntitle: ATP\n---\nWhat is ATP?\n???\nEnergy currency of the cell\n",
    )
    .unwrap();
    fs::write(
        path.join("bio/q1.md"),
        "---\nid: 0000000000000000000000000B\nkind: question\ntitle: DNA\n---\nWhy double helix?\n???\nBase pair hydrogen bonds\n",
    )
    .unwrap();
    fs::write(
        path.join("bio/n1.md"),
        "---\nid: 0000000000000000000000000C\nkind: note\ntitle: Mitosis\n---\nCell division into two daughter nuclei.\n",
    )
    .unwrap();
    let (session, _) = open_vault(&path.to_string_lossy()).unwrap();
    (TempDir { path }, session)
}

#[test]
fn encode_loader_scaffolds_cards_questions_and_notes() {
    let (_dir, session) = make_vault("encode");
    let items = load_encode_items(&session, None, UnixMs(1_000_000_000), 8).unwrap();
    assert_eq!(items.len(), 3);
    assert!(items.iter().any(|i| i.scaffold == ScaffoldKind::WorkedCue));
    assert!(
        items
            .iter()
            .any(|i| i.scaffold == ScaffoldKind::ElaborativePrompt)
    );
    assert!(
        items
            .iter()
            .any(|i| i.scaffold == ScaffoldKind::ConceptChunk)
    );
}

#[test]
fn game_pool_loaders_preserve_uids_and_blitz_refuses_all_new_vault() {
    let (_dir, session) = make_vault("games");
    let now = UnixMs(1_000_000_000);
    let survival = load_survival_items(&session, None, now, 10).unwrap();
    assert_eq!(survival.len(), 2);
    assert!(survival.iter().all(|s| s.is_due_or_weak));

    let seq = load_sequence_steps(&session, None, now, 8, 42).unwrap();
    assert_eq!(seq.len(), 2);
    assert!(seq.iter().enumerate().any(|(i, s)| s.target_pos != i));

    let grid = load_quiz_grid_cells(&session, None, now, 6).unwrap();
    assert_eq!(grid.len(), 2);
    assert_eq!(grid[0].tier, 100);
    assert_eq!(grid[1].tier, 200);

    let blitz = check_scope_blitz_eligibility(&session, None, now).unwrap();
    assert!(matches!(blitz, BlitzEligibility::Refused { .. }));
}
