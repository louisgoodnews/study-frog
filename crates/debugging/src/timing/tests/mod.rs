use std::time::Duration;

use crate::timing::{format_timing, time_it};

#[test]
fn format_shows_milliseconds_with_three_decimals() {
    assert_eq!(
        format_timing("load", Duration::from_micros(1_500)),
        "load took 1.500 ms"
    );
}

#[test]
fn time_it_returns_the_result_of_the_operation() {
    assert_eq!(time_it("sum", || 2 + 3), 5);
}
