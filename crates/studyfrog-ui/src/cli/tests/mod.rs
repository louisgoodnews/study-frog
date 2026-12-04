use std::path::Path;

use studyfrog_config::paths::app_paths;

use super::*;

fn args(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_owned()).collect()
}

#[test]
fn logs_options_have_defaults_and_can_be_combined() {
    let default = parse_logs_args(&[]).unwrap();
    assert_eq!(
        (default.tail, default.follow, default.json),
        (50, false, false)
    );
    let all = parse_logs_args(&args(&["--tail", "7", "--follow", "--json"])).unwrap();
    assert_eq!((all.tail, all.follow, all.json), (7, true, true));
}

#[test]
fn bad_logs_options_say_what_is_wrong() {
    assert!(
        parse_logs_args(&args(&["--tail"]))
            .unwrap_err()
            .contains("number")
    );
    assert!(
        parse_logs_args(&args(&["--tail", "x"]))
            .unwrap_err()
            .contains("not a number")
    );
    assert!(
        parse_logs_args(&args(&["--loud"]))
            .unwrap_err()
            .contains("--loud")
    );
}

#[test]
fn only_what_was_added_is_read_and_a_rotated_log_is_read_again() {
    let dir = std::env::temp_dir().join(format!("studyfrog-cli-{}", std::process::id()));
    fs::create_dir_all(&dir).unwrap();
    let log = dir.join("studyfrog.log");
    fs::write(&log, "one\n").unwrap();
    let (first, seen) = read_new(&log, 0).unwrap();
    assert_eq!((first.as_slice(), seen), (b"one\n".as_slice(), 4));
    assert_eq!(read_new(&log, seen).unwrap(), (Vec::new(), 4));
    fs::write(&log, "one\ntwo\n").unwrap();
    assert_eq!(read_new(&log, seen).unwrap(), (b"two\n".to_vec(), 8));
    fs::write(&log, "new\n").unwrap();
    assert_eq!(read_new(&log, 8).unwrap(), (b"new\n".to_vec(), 4));
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn the_paths_report_names_every_directory_and_both_logs() {
    let root = Path::new("/s");
    let report = paths_report(&app_paths(root));
    let config = root.join("config");
    let json_log = root.join("logs").join("console.jsonl");
    assert!(report.contains(&format!("config    {}\n", config.display())));
    assert!(report.contains(&format!("json log  {}\n", json_log.display())));
    assert_eq!(report.lines().count(), 9);
}
