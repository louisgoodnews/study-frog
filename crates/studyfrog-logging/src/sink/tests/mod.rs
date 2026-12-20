use std::io::Write;

use tracing_appender::rolling::Rotation as Roll;

use crate::config::{FileConfig, Rotation};
use crate::error::InitError;
use crate::sink::size::size_writer;
use crate::sink::{open_file, roll_of};

#[test]
fn rotations_map_to_the_appender_rotations() {
    assert_eq!(roll_of(Rotation::Minutely), Some(Roll::MINUTELY));
    assert_eq!(roll_of(Rotation::Hourly), Some(Roll::HOURLY));
    assert_eq!(roll_of(Rotation::Daily), Some(Roll::DAILY));
    assert_eq!(roll_of(Rotation::Never), Some(Roll::NEVER));
    assert_eq!(roll_of(Rotation::Size), None);
}

#[test]
fn size_rotation_starts_a_new_file_and_keeps_the_given_count() {
    let dir = std::env::temp_dir().join("logging-sink-size-rotation");
    let _ = std::fs::remove_dir_all(&dir);
    let mut writer = size_writer(&dir, "app", 2, 10).expect("open");
    writer.write_all(b"aaaaaaaa").expect("write");
    writer.write_all(b"bbbbbbbb").expect("write");
    writer.write_all(b"cccccccc").expect("write");
    let current = std::fs::read_to_string(dir.join("app.log")).expect("read");
    let copy = std::fs::read_to_string(dir.join("app.log.1")).expect("read");
    assert_eq!(current, "cccccccc");
    assert_eq!(copy, "bbbbbbbb");
    assert!(!dir.join("app.log.2").exists());
}

#[test]
fn size_rotation_with_three_kept_files_shifts_them_in_order() {
    let dir = std::env::temp_dir().join("logging-sink-size-three-kept");
    let _ = std::fs::remove_dir_all(&dir);
    let mut writer = size_writer(&dir, "app", 3, 10).expect("open");
    for chunk in [b"aaaaaaaa", b"bbbbbbbb", b"cccccccc", b"dddddddd"] {
        writer.write_all(chunk).expect("write");
    }
    assert_eq!(
        std::fs::read_to_string(dir.join("app.log")).expect("read"),
        "dddddddd"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("app.log.1")).expect("read"),
        "cccccccc"
    );
    assert_eq!(
        std::fs::read_to_string(dir.join("app.log.2")).expect("read"),
        "bbbbbbbb"
    );
    assert!(!dir.join("app.log.3").exists());
}

#[test]
fn zero_files_to_keep_is_rejected_before_any_file_is_created() {
    let dir = std::env::temp_dir().join("logging-sink-zero-keep");
    let file = FileConfig {
        directory: dir.clone(),
        prefix: "app".into(),
        rotation: Rotation::Daily,
        keep: 0,
    };
    let result = open_file(&file);
    assert!(matches!(result, Err(InitError::File(_))));
    assert!(!dir.exists());
}
