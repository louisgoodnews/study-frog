//! At the due date, familiarity does not tell recalled reviews from forgotten ones.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

#[test]
fn at_the_due_date_recall_does_not_depend_on_familiarity_because_fsrs_equalises_it() {
    let mut all = Vec::new();
    for seed in 1..=3 {
        all.extend(points_for(seed));
    }
    let overall = auc(&all);
    println!("all seeds: {} reviews, AUC {overall:.3}", all.len());
    assert!((0.45..0.55).contains(&overall), "AUC {overall}");
}
