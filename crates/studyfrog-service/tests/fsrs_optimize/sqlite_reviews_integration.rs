use super::*;

#[test]
pub(super) fn sqlite_reviews_integration() {
    let env = env();
    let item = Uid(11);

    let empty = load_review_records(&env.conn).unwrap();
    assert!(empty.is_empty());

    // Add first review
    insert_review(
        &env.conn,
        &Review {
            item,
            rating: Rating::Good,
            at: UnixMs(1_000_000),
            elapsed_days: 0.0,
        },
    )
    .unwrap();

    // After 1 review: 0 evaluation samples
    assert!(load_review_records(&env.conn).unwrap().is_empty());

    // Add second and third reviews
    insert_review(
        &env.conn,
        &Review {
            item,
            rating: Rating::Good,
            at: UnixMs(1_086_400_000),
            elapsed_days: 1.0,
        },
    )
    .unwrap();
    insert_review(
        &env.conn,
        &Review {
            item,
            rating: Rating::Again,
            at: UnixMs(1_172_800_000),
            elapsed_days: 3.0,
        },
    )
    .unwrap();

    let loaded = load_review_records(&env.conn).unwrap();
    assert_eq!(loaded.len(), 2);
    assert!(loaded[0].recalled);
    assert!(!loaded[1].recalled);

    let loaded_with_p = load_review_records_with_params(&env.conn, &params_default()).unwrap();
    assert_eq!(loaded_with_p.len(), 2);

    let metrics = run_fsrs_optimization(&loaded, None)
        .expect("metrics should be calculated for loaded records");
    assert_eq!(metrics.sample_count, 2);
}

#[test]
pub(super) fn a_calibrated_first_state_differs_only_when_there_are_observations() {
    use studyfrog_service::fsrs_optimize::reviews_to_records_calibrated;
    let params = params_default();
    let item = Uid(12);
    let first = Review {
        item,
        rating: Rating::Good,
        at: UnixMs(1_000_000),
        elapsed_days: 0.0,
    };
    let second = Review {
        item,
        rating: Rating::Good,
        at: UnixMs(1_086_400_000),
        elapsed_days: 1.0,
    };
    let plain = reviews_to_records(&[first, second], &params);
    assert_eq!(
        reviews_to_records_calibrated(&[first, second], &params, &[]),
        plain
    );
    let slow = reviews_to_records_calibrated(&[first, second], &params, &[9.0; 20]);
    assert_eq!(slow.len(), 1);
    assert!(
        slow[0].difficulty > plain[0].difficulty,
        "{slow:?} vs {plain:?}"
    );
}
