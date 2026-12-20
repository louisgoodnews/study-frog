//! The skip rule of the verified-model record (DEC-0103): a hash may be skipped only for the same path and an
//! unchanged fingerprint, checked more than the racy window after the change time. No file is read here.

use std::path::{Path, PathBuf};

use studyfrog_slm::verified::{Fingerprint, RACY_WINDOW_NS, VerifiedRecord, may_skip};

const CTIME: i64 = 1_800_000_000_000_000_000;

fn fingerprint(ctime_ns: i64) -> Fingerprint {
    Fingerprint {
        len: 2_232_985_336,
        dev: 66,
        ino: 4242,
        mtime_ns: CTIME - 1_000,
        ctime_ns,
    }
}

fn record(path: &str, fingerprint: Option<Fingerprint>, verified_at_ns: i64) -> VerifiedRecord {
    VerifiedRecord {
        path: PathBuf::from(path),
        sha256: "de633614afb8b25f625c7c9d8596e33cb6eb71a4854bd5e3d1acd767483f5bae".to_owned(),
        fingerprint,
        verified_at_ns,
    }
}

#[test]
fn an_unchanged_file_checked_after_the_racy_window_is_skipped() {
    let rec = record(
        "/m/model.safetensors",
        Some(fingerprint(CTIME)),
        CTIME + RACY_WINDOW_NS + 1,
    );
    assert!(may_skip(
        &rec,
        Path::new("/m/model.safetensors"),
        Some(&fingerprint(CTIME))
    ));
}

#[test]
fn a_check_inside_the_racy_window_is_not_trusted() {
    let rec = record(
        "/m/model.safetensors",
        Some(fingerprint(CTIME)),
        CTIME + RACY_WINDOW_NS / 2,
    );
    assert!(!may_skip(
        &rec,
        Path::new("/m/model.safetensors"),
        Some(&fingerprint(CTIME))
    ));
}

#[test]
fn a_check_exactly_two_seconds_after_the_change_time_is_still_racy() {
    let rec = record(
        "/m/model.safetensors",
        Some(fingerprint(CTIME)),
        CTIME + RACY_WINDOW_NS,
    );
    assert!(!may_skip(
        &rec,
        Path::new("/m/model.safetensors"),
        Some(&fingerprint(CTIME))
    ));
}

#[test]
fn a_moved_change_time_means_the_file_changed() {
    let rec = record(
        "/m/model.safetensors",
        Some(fingerprint(CTIME)),
        CTIME + RACY_WINDOW_NS + 1,
    );
    let changed = fingerprint(CTIME + 5);
    assert!(!may_skip(
        &rec,
        Path::new("/m/model.safetensors"),
        Some(&changed)
    ));
}

#[test]
fn another_path_is_never_skipped() {
    let rec = record(
        "/m/a.safetensors",
        Some(fingerprint(CTIME)),
        CTIME + RACY_WINDOW_NS + 1,
    );
    assert!(!may_skip(
        &rec,
        Path::new("/m/b.safetensors"),
        Some(&fingerprint(CTIME))
    ));
}

#[test]
fn a_record_without_a_fingerprint_or_a_platform_without_one_never_skips() {
    let no_record = record("/m/model.safetensors", None, CTIME + RACY_WINDOW_NS + 1);
    assert!(!may_skip(
        &no_record,
        Path::new("/m/model.safetensors"),
        Some(&fingerprint(CTIME))
    ));
    let rec = record(
        "/m/model.safetensors",
        Some(fingerprint(CTIME)),
        CTIME + RACY_WINDOW_NS + 1,
    );
    assert!(!may_skip(&rec, Path::new("/m/model.safetensors"), None));
}
