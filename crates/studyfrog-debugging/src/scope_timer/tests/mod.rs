use crate::scope_timer::{elapsed_us, timed};

#[test]
fn elapsed_time_grows_and_is_in_microseconds() {
    let timer = timed("debug-timer", "busy wait");
    // Busy-wait for about 1 ms. Thread sleeps are disallowed by clippy.toml.
    while elapsed_us(&timer) < 1_000 {}
    assert!(elapsed_us(&timer) >= 1_000);
}

#[test]
fn timer_keeps_its_area_and_name() {
    let timer = timed("ui", "draw");
    assert_eq!((timer.area.as_str(), timer.name.as_str()), ("ui", "draw"));
}
