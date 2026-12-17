use super::*;

/// Load historical reviews from SQLite and convert them into FSRS optimization samples using custom
/// params. With `calibrated`, each item's first state starts from the calibrated prior (STORY-0177).
pub fn load_review_records_calibrated(
    conn: &Connection,
    params: &Params,
    calibrated: bool,
) -> Result<Vec<ReviewRecord>, StoreError> {
    let all = load_all_reviews_timed(conn)?;
    let observations = if calibrated {
        first_observations(&all)
    } else {
        Vec::new()
    };
    let mut items: Vec<_> = all.into_iter().collect();
    items.sort_by_key(|(uid, _)| *uid);
    let mut records = Vec::new();
    for (_uid, mut timed_reviews) in items {
        timed_reviews.sort_by_key(|(r, _)| r.at.0);
        let observed = timed_reviews
            .first()
            .map_or_else(Vec::new, |(r, _)| observed_before(&observations, r.at.0));
        let reviews: Vec<Review> = timed_reviews.into_iter().map(|(r, _)| r).collect();
        records.extend(reviews_to_records_calibrated(&reviews, params, &observed));
    }
    Ok(records)
}

/// Load historical reviews from SQLite and convert them into FSRS optimization samples using custom params.
pub fn load_review_records_with_params(
    conn: &Connection,
    params: &Params,
) -> Result<Vec<ReviewRecord>, StoreError> {
    load_review_records_calibrated(conn, params, false)
}

/// Load historical reviews from SQLite and convert them into FSRS optimization samples using default params.
pub fn load_review_records(conn: &Connection) -> Result<Vec<ReviewRecord>, StoreError> {
    load_review_records_with_params(conn, &params_default())
}
