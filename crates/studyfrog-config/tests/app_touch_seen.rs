//! BUG-0063, DEC-0011: `touch_seen` in `app.toml` is off by default and survives a save and a load.
use studyfrog_config::app::{parse_app_settings, render_app_settings};

#[test]
fn a_file_without_the_key_loads_with_touch_seen_off() {
    let s = parse_app_settings("reading_wpm = 200\n").expect("valid");
    assert!(!s.touch_seen);
}

#[test]
fn touch_seen_is_written_only_when_set_and_reads_back() {
    let mut s = parse_app_settings("").expect("valid");
    assert!(!render_app_settings(&s).contains("touch_seen"));
    s.touch_seen = true;
    let text = render_app_settings(&s);
    assert!(text.contains("touch_seen = true"));
    assert!(parse_app_settings(&text).expect("valid").touch_seen);
}
