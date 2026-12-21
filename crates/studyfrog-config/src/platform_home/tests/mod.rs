use std::path::PathBuf;

use super::platform_app_home;

#[test]
fn unix_rule_is_unchanged() {
    let unix = |own: Option<&str>, xdg: Option<&str>, home: Option<&str>| {
        platform_app_home(false, own, xdg, home, Some(r"C:\x"))
    };
    let share = PathBuf::from("/home/u/.local/share/studyfrog");
    assert_eq!(unix(None, None, Some("/home/u")), Some(share));
    assert_eq!(
        unix(None, Some("/x"), Some("/home/u")),
        Some(PathBuf::from("/x/studyfrog"))
    );
    assert_eq!(unix(Some("/own"), None, None), Some(PathBuf::from("/own")));
    assert_eq!(unix(None, None, None), None);
}

#[test]
fn windows_uses_local_app_data() {
    let local = r"C:\Users\u\AppData\Local";
    let home = platform_app_home(true, None, None, Some(r"C:\Users\u"), Some(local));
    assert_eq!(home, Some(PathBuf::from(local).join("studyfrog")));
}

#[test]
fn windows_ignores_xdg_and_home() {
    let home = platform_app_home(true, None, Some("/x"), Some("/home/u"), None);
    assert_eq!(home, None);
}

#[test]
fn studyfrog_home_wins_on_windows() {
    let home = platform_app_home(true, Some(r"D:\isolated"), None, None, Some(r"C:\L"));
    assert_eq!(home, Some(PathBuf::from(r"D:\isolated")));
}

#[test]
fn empty_values_count_as_unset_on_windows() {
    let home = platform_app_home(true, Some(""), None, None, Some(""));
    assert_eq!(home, None);
}
