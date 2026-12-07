use crate::crash::{CrashReport, file_name, list, render, write};

fn sample() -> CrashReport {
    CrashReport {
        version: "0.1.0".into(),
        unix_seconds: 1_700_000_000,
        arguments: vec!["app".into(), "run".into()],
        config: "{\"level\": \"info\"}".into(),
        recent: vec!["INFO app: started".into()],
        message: "boom".into(),
        location: "src/main.rs:3:5".into(),
        backtrace: "frame 0".into(),
    }
}

#[test]
fn render_has_the_fixed_layout() {
    let text = render(&sample());
    assert!(text.starts_with("crash report\nversion: 0.1.0\n"));
    assert!(text.contains("arguments: app run\n"));
    assert!(text.contains("message: boom\n"));
    assert!(text.contains("config:\n{\"level\": \"info\"}\n"));
    assert!(text.contains("recent log lines:\nINFO app: started\n"));
    assert!(text.ends_with("backtrace:\nframe 0\n"));
}

#[test]
fn file_name_carries_time_and_process() {
    assert_eq!(file_name(1_700_000_000, 42), "crash-1700000000-42.txt");
}

#[test]
fn write_creates_the_directory_and_the_file() {
    let dir = std::env::temp_dir().join(format!("crash-write-{}", std::process::id()));
    let path = write(&dir, &sample(), 7).expect("writes");
    assert_eq!(
        std::fs::read_to_string(&path).expect("reads"),
        render(&sample())
    );
    assert_eq!(list(&dir).expect("lists"), vec![path]);
    std::fs::remove_dir_all(&dir).expect("cleanup");
}

#[test]
fn a_missing_directory_has_no_reports() {
    let dir = std::env::temp_dir().join("crash-missing-directory-never-created");
    assert!(list(&dir).expect("lists").is_empty());
}

#[test]
fn list_ignores_files_that_are_not_reports() {
    let dir = std::env::temp_dir().join(format!("crash-list-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("creates");
    std::fs::write(dir.join("notes.txt"), "x").expect("writes");
    std::fs::write(dir.join("crash-1-1.txt"), "x").expect("writes");
    let found = list(&dir).expect("lists");
    assert_eq!(found.len(), 1);
    std::fs::remove_dir_all(&dir).expect("cleanup");
}
