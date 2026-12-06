#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The vault settings file: the default, a parsed file, and errors reported by file.

mod common;

use common::vault::write;
use studyfrog_core::scheduler::Scheduler;
use studyfrog_store::error::StoreError;
use studyfrog_store::vault_config::read_vault_settings;

#[test]
fn vault_settings_default_parse_and_report_errors_by_file() {
    let dir = common::temp_dir("vault-cfg");
    let r = &dir.path;
    assert_eq!(read_vault_settings(r).unwrap().scheduler, Scheduler::Fsrs);
    write(
        r,
        "studyfrog.toml",
        "[srs]\nscheduler = \"sm2\"\nmaximum_interval_days = 90\n",
    );
    let s = read_vault_settings(r).unwrap();
    assert_eq!((s.scheduler, s.maximum_interval_days), (Scheduler::Sm2, 90));
    write(r, "studyfrog.toml", "[srs]\nscheduler = \"nope\"\n");
    match read_vault_settings(r).unwrap_err() {
        StoreError::Config { path, message } => {
            assert_eq!(path, "studyfrog.toml");
            assert!(
                message.contains("line 2") && message.contains("scheduler"),
                "{message}"
            );
        }
        other => panic!("{other:?}"),
    }
}
