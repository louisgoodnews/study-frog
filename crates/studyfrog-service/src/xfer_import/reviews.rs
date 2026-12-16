//! Replaying an imported item's review history into the store.

use studyfrog_core::review::Review;
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_store::reviews::insert_review;
use studyfrog_store::schedule::save_mem_state;

use crate::rerate::replay_fsrs;
use crate::session::{VaultSession, current_settings};
use crate::settings::params_for;
use crate::xfer_model::XItem;

/// Store the reviews of `item` under `uid`, then rebuild its memory state from them.
pub(super) fn insert_reviews(session: &VaultSession, uid: Uid, item: &XItem) {
    let reviews: Vec<Review> = item
        .reviews
        .iter()
        .map(|r| Review {
            item: uid,
            rating: r.rating,
            at: UnixMs(r.at_ms),
            elapsed_days: r.elapsed_days,
        })
        .collect();
    for r in &reviews {
        let _ = insert_review(&session.conn, r);
    }
    let params = params_for(&current_settings(session), None);
    if let Some(mem) = replay_fsrs(&reviews, &params) {
        let _ = save_mem_state(&session.conn, uid, &mem);
    }
}
