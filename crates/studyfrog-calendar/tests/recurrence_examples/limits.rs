//! Limits, cancellations and far-future windows of recurring sessions.

use super::{d, dates, session};
use studyfrog_calendar::session::{Ends, Repeat};

#[test]
fn limits_and_cancellations() {
    let mut s = session(d(2026, 11, 1), Repeat::Daily { every: 1 }, Ends::After(5));
    s.cancelled = vec![d(2026, 11, 2)];
    assert_eq!(
        dates(&s, d(2026, 11, 1), d(2026, 12, 31)),
        [
            d(2026, 11, 1),
            d(2026, 11, 3),
            d(2026, 11, 4),
            d(2026, 11, 5)
        ],
        "a cancelled day still counts towards the five"
    );
    let until = session(
        d(2026, 11, 1),
        Repeat::Daily { every: 3 },
        Ends::On(d(2026, 11, 10)),
    );
    assert_eq!(
        dates(&until, d(2026, 11, 1), d(2027, 1, 1)),
        [
            d(2026, 11, 1),
            d(2026, 11, 4),
            d(2026, 11, 7),
            d(2026, 11, 10)
        ]
    );
}

#[test]
fn a_far_future_window_is_cheap_and_correct() {
    let s = session(
        d(2024, 1, 1),
        Repeat::Weekly {
            every: 1,
            days: 0b0000001,
        },
        Ends::Forever,
    );
    let got = dates(&s, d(2030, 1, 1), d(2030, 1, 31));
    assert_eq!(
        got,
        [
            d(2030, 1, 7),
            d(2030, 1, 14),
            d(2030, 1, 21),
            d(2030, 1, 28)
        ]
    );
}
