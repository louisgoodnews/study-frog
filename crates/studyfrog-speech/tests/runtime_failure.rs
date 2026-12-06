//! Failure messages for the runtime (STORY-0325): a missing program names its path, a missing DLL is named as one, a
//! non-zero exit gives the code and the first error line, and no reason is ever empty.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::io;
use std::path::Path;

use studyfrog_speech::runtime_failure::{
    WINDOWS_MISSING_DLL, check_binary, exit_reason, first_line, is_missing_dll, start_reason,
};

#[test]
fn missing_program_names_its_path() {
    let err = check_binary(Path::new("no-such-dir/sherpa-onnx-offline.exe")).unwrap_err();
    let reason = start_reason(&err, true);
    assert!(reason.contains("no-such-dir"), "{reason}");
    assert!(reason.contains("not found"), "{reason}");
}

#[test]
fn windows_missing_dll_is_named_as_a_dll() {
    let err = io::Error::from_raw_os_error(WINDOWS_MISSING_DLL);
    assert!(is_missing_dll(&err, true));
    assert!(
        !is_missing_dll(&err, false),
        "the code means a DLL on Windows only"
    );
    let reason = start_reason(&err, true);
    assert!(reason.contains("DLL"), "{reason}");
    assert!(reason.contains("PATH"), "{reason}");
}

#[test]
fn not_found_without_a_dll_code_is_a_missing_program() {
    let err = io::Error::new(io::ErrorKind::NotFound, "gone");
    assert!(!is_missing_dll(&err, true));
    assert_eq!(
        start_reason(&err, true),
        "the speech runtime program was not found: gone"
    );
}

#[test]
fn other_start_failures_keep_the_os_text() {
    let err = io::Error::new(io::ErrorKind::PermissionDenied, "denied");
    let reason = start_reason(&err, false);
    assert_eq!(reason, "the speech runtime could not start: denied");
}

#[test]
fn exit_reason_gives_code_and_first_error_line() {
    let stderr = b"\n  \nerror while loading shared libraries: libx.so\nmore\n";
    let reason = exit_reason(Some(127), stderr);
    assert_eq!(
        reason,
        "the speech runtime failed (exit code 127): error while loading shared libraries: libx.so"
    );
}

#[test]
fn exit_reason_without_error_text_still_says_something() {
    let reason = exit_reason(Some(1), b"   \n");
    assert!(reason.contains("exit code 1"), "{reason}");
    assert!(reason.contains("printed no error text"), "{reason}");
    assert!(!reason.is_empty());
}

#[test]
fn exit_reason_after_a_signal_is_not_empty() {
    let reason = exit_reason(None, b"");
    assert!(reason.contains("signal"), "{reason}");
}

#[test]
fn first_line_is_trimmed_shortened_and_absent_when_blank() {
    assert_eq!(first_line(b"  hello  \nsecond"), Some("hello".to_string()));
    assert_eq!(first_line(b" \n \n"), None);
    let long = "x".repeat(1000);
    assert_eq!(
        first_line(long.as_bytes()).map(|l| l.chars().count()),
        Some(300)
    );
}
