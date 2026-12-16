//! Restoring a backup: unpack it into a new, empty folder and never overwrite anything.

mod config;
mod entries;
mod files;
mod read;
mod report;
mod unpack;

pub use self::read::read_manifest;
pub use self::report::RestoreReport;
pub use self::unpack::restore_backup;
