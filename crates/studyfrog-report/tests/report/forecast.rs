//! The projection of due items and new items, and its comparison with what happened.
#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure

use super::*;

#[test]
fn a_projection_follows_the_intervals_and_adds_lapses_and_new_items() {
    let m = Model {
        growth: 2.0,
        first_interval_days: 2.0,
        lapse_rate: 0.0,
        new_per_day: 0.0,
    };
    let due_today = [ScheduledItem {
        due_day: 10,
        interval_days: 1.0,
    }];
    let f = forecast(&due_today, &m, 10, 12);
    let busy: Vec<usize> = f
        .iter()
        .enumerate()
        .filter(|(_, x)| **x > 0.0)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(busy, [0, 2, 6], "today, then gaps of 2 and 4 days");
    let overdue = [ScheduledItem {
        due_day: 3,
        interval_days: 1.0,
    }];
    assert_eq!(
        forecast(&overdue, &m, 10, 3)[0],
        1.0,
        "overdue items count today"
    );

    let lapses = Model {
        lapse_rate: 0.5,
        ..m
    };
    assert_eq!(forecast(&due_today, &lapses, 10, 3), [1.0, 0.5, 1.0]);

    let fresh = Model {
        new_per_day: 2.0,
        ..m
    };
    let f = forecast(&[], &fresh, 0, 6);
    assert_eq!(
        f,
        [2.0, 2.0, 4.0, 4.0, 4.0, 4.0],
        "new items come back after 2, then 4 days"
    );
    assert_eq!(forecast(&[], &model_default(), 0, 5), [0.0; 5]);
}

#[test]
fn comparing_a_forecast_with_what_happened() {
    let same = compare(&[1.0, 2.0, 3.0], &[1, 2, 3]);
    assert_eq!(
        (same.mae_per_day, same.weekly_error, same.bias),
        (0.0, 0.0, 0.0)
    );
    let over = compare(&[2.0; 14], &[1; 14]);
    assert_eq!((over.days, over.mae_per_day), (14, 1.0));
    assert!((over.weekly_error - 1.0).abs() < 1e-6 && (over.bias - 1.0).abs() < 1e-6);
    assert_eq!(compare(&[], &[]).days, 0);
}
