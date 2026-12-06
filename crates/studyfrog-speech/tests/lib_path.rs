//! The library search path value per platform (STORY-0325): the runtime's folders first, the existing value kept
//! after them, the platform separator between entries, and no stray separator when there is no existing value.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

use studyfrog_speech::lib_path::{library_dirs, library_value, library_var};

#[test]
fn windows_uses_path_and_linux_uses_ld_library_path() {
    assert_eq!(library_var(true), "PATH");
    assert_eq!(library_var(false), "LD_LIBRARY_PATH");
}

#[test]
fn windows_prepends_runtime_folders_to_existing_path() {
    let dirs = vec![PathBuf::from(r"C:\m\bin"), PathBuf::from(r"C:\m\lib")];
    let existing = OsString::from(r"C:\Windows;C:\Tools");
    let value = library_value(&dirs, Some(existing.as_os_str()), true);
    assert_eq!(
        value,
        OsString::from(r"C:\m\bin;C:\m\lib;C:\Windows;C:\Tools")
    );
}

#[test]
fn linux_prepends_with_colon_separator() {
    let dirs = vec![PathBuf::from("/m/bin"), PathBuf::from("/m/lib")];
    let existing = OsString::from("/usr/lib");
    let value = library_value(&dirs, Some(existing.as_os_str()), false);
    assert_eq!(value, OsString::from("/m/bin:/m/lib:/usr/lib"));
}

#[test]
fn no_existing_value_leaves_no_trailing_separator() {
    let dirs = vec![PathBuf::from(r"C:\m\bin"), PathBuf::from(r"C:\m\lib")];
    assert_eq!(
        library_value(&dirs, None, true),
        OsString::from(r"C:\m\bin;C:\m\lib")
    );
    let linux = vec![PathBuf::from("/m/bin"), PathBuf::from("/m/lib")];
    assert_eq!(
        library_value(&linux, Some(OsStr::new("")), false),
        OsString::from("/m/bin:/m/lib")
    );
}

#[test]
fn library_dirs_are_program_folder_then_lib_and_skip_empty_paths() {
    let dirs = library_dirs(Path::new("rt/bin/prog.exe"), Path::new("rt/lib"));
    assert_eq!(dirs, vec![PathBuf::from("rt/bin"), PathBuf::from("rt/lib")]);
    let bare = library_dirs(Path::new("prog"), Path::new(""));
    assert!(
        bare.is_empty(),
        "a bare program name has no folder: {bare:?}"
    );
}
