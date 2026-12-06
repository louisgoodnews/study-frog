//! Tests for match mode mismatches, completion and the time display.

use studyfrog_rehearsal::match_mode::{
    MatchOutcome, TileKind, TileStatus, compute_match_score, format_match_time, match_session_new,
    select_tile, update_match_timer,
};

fn sample_pairs() -> Vec<(String, String)> {
    vec![
        ("Mitochondria".into(), "Powerhouse of the cell".into()),
        ("Ribosome".into(), "Protein synthesis".into()),
        ("Nucleus".into(), "Genetic material".into()),
        ("Chloroplast".into(), "Photosynthesis".into()),
        ("Vacuole".into(), "Storage organelle".into()),
        ("Golgi".into(), "Packaging and secretion".into()),
    ]
}

#[test]
fn test_mismatch_penalty_and_reset() {
    let pairs = sample_pairs();
    let mut session = match_session_new(&pairs, 1000, 42);

    let tile_a = session.tiles.iter().position(|t| t.pair_id == 0).unwrap();
    let tile_b = session.tiles.iter().position(|t| t.pair_id == 1).unwrap();

    select_tile(&mut session, tile_a, 1500);
    let outcome = select_tile(&mut session, tile_b, 2000);
    assert_eq!(outcome, MatchOutcome::Mismatch { penalty_ms: 1000 });
    assert_eq!(session.mismatches, 1);
    assert_eq!(session.penalty_ms, 1000);
    assert_eq!(session.streak, 0);
    assert_eq!(
        session.tiles[tile_a].status,
        TileStatus::Mismatch { until_ms: 3000 }
    );
    assert_eq!(
        session.tiles[tile_b].status,
        TileStatus::Mismatch { until_ms: 3000 }
    );

    update_match_timer(&mut session, 2500);
    assert_eq!(
        session.tiles[tile_a].status,
        TileStatus::Mismatch { until_ms: 3000 }
    );

    update_match_timer(&mut session, 3001);
    assert_eq!(session.tiles[tile_a].status, TileStatus::Idle);
    assert_eq!(session.tiles[tile_b].status, TileStatus::Idle);
}

#[test]
fn test_mismatch_cleared_by_early_selection() {
    let pairs = sample_pairs();
    let mut session = match_session_new(&pairs, 0, 42);

    let tile_a = session.tiles.iter().position(|t| t.pair_id == 0).unwrap();
    let tile_b = session.tiles.iter().position(|t| t.pair_id == 1).unwrap();
    let tile_c = session.tiles.iter().position(|t| t.pair_id == 2).unwrap();

    select_tile(&mut session, tile_a, 100);
    select_tile(&mut session, tile_b, 200);

    let res = select_tile(&mut session, tile_c, 300);
    assert_eq!(res, MatchOutcome::Selected(tile_c));
    assert_eq!(session.tiles[tile_a].status, TileStatus::Idle);
    assert_eq!(session.tiles[tile_b].status, TileStatus::Idle);
    assert_eq!(session.tiles[tile_c].status, TileStatus::Selected);
}

#[test]
fn test_full_session_completion() {
    let pairs = sample_pairs();
    let mut session = match_session_new(&pairs, 0, 42);

    for pair_id in 0..6 {
        let p = session
            .tiles
            .iter()
            .position(|t| t.pair_id == pair_id && t.kind == TileKind::Prompt)
            .unwrap();
        let a = session
            .tiles
            .iter()
            .position(|t| t.pair_id == pair_id && t.kind == TileKind::Answer)
            .unwrap();
        select_tile(&mut session, p, (pair_id as u32) * 1000);
        let outcome = select_tile(&mut session, a, (pair_id as u32) * 1000 + 500);
        if pair_id == 5 {
            assert!(matches!(outcome, MatchOutcome::Completed { .. }));
        }
    }

    assert!(session.completed);
    assert_eq!(session.pairs_remaining, 0);
    assert_eq!(session.streak, 6);
    assert_eq!(session.best_streak, 6);

    let ignored = select_tile(&mut session, 0, 10_000);
    assert_eq!(ignored, MatchOutcome::Ignored);

    let score = compute_match_score(&session);
    assert!(score > 6000);
}

#[test]
fn test_format_match_time() {
    assert_eq!(format_match_time(0), "00:00.0");
    assert_eq!(format_match_time(14_350), "00:14.3");
    assert_eq!(format_match_time(65_200), "01:05.2");
}
