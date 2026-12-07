use tracing_appender::rolling::Rotation as Roll;

use crate::config::{FileConfig, Rotation};
use crate::error::InitError;
use crate::sink::{open_file, roll_of};

#[test]
fn rotations_map_to_the_appender_rotations() {
    assert_eq!(roll_of(Rotation::Minutely), Roll::MINUTELY);
    assert_eq!(roll_of(Rotation::Hourly), Roll::HOURLY);
    assert_eq!(roll_of(Rotation::Daily), Roll::DAILY);
    assert_eq!(roll_of(Rotation::Never), Roll::NEVER);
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
