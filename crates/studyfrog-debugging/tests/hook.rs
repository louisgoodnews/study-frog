//! End-to-end: a panic in a thread writes a crash report, and the panic still propagates.
//!
//! The panic hook is process-wide, so this file holds a single test.

use studyfrog_debugging::{HookSettings, install, list};

#[test]
fn a_panic_writes_a_crash_report_and_still_propagates() {
    let dir = std::env::temp_dir().join(format!("debugging-hook-{}", std::process::id()));
    install(HookSettings {
        report_dir: dir.clone(),
        version: "9.9.9".into(),
        arguments: vec!["app".into(), "run".into()],
        config: "{}".into(),
    });

    let handle = std::thread::spawn(|| -> () { panic!("boom from the hook test") });
    assert!(
        handle.join().is_err(),
        "the panic must still reach the caller"
    );

    let reports = list(&dir).expect("lists the report directory");
    assert_eq!(reports.len(), 1);
    let text = std::fs::read_to_string(&reports[0]).expect("reads the report");
    assert!(text.contains("message: boom from the hook test"));
    assert!(text.contains("version: 9.9.9"));
    assert!(text.contains("arguments: app run"));
    std::fs::remove_dir_all(&dir).expect("cleanup");
}
