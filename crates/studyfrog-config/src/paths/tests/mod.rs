use super::*;

#[test]
fn the_override_wins_then_the_data_home_then_the_home_directory() {
    let path = |a, b, c| app_home(a, b, c).unwrap();
    assert_eq!(path(Some("/t"), Some("/x"), Some("/h")), Path::new("/t"));
    assert_eq!(
        path(None, Some("/x"), Some("/h")),
        Path::new("/x/studyfrog")
    );
    assert_eq!(
        path(Some(""), Some(""), Some("/h")),
        Path::new("/h/.local/share/studyfrog")
    );
    assert_eq!(app_home(None, None, None), None);
}

#[test]
fn every_directory_sits_inside_the_home() {
    let p = app_paths(Path::new("/s"));
    assert_eq!(p.config, Path::new("/s/config"));
    assert_eq!(p.logs, Path::new("/s/logs"));
    assert_eq!(p.models, Path::new("/s/models"));
    assert_eq!(p.run, Path::new("/s/run"));
}
