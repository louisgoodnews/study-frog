//! Backups and restores: one tar archive with the vault's files, a consistent copy of its database
//! (reviews, runs, the board and the calendar live there), and optionally the app settings and keys.
//! A restore goes into a new, empty folder and never overwrites anything.

use crate::session::{ServiceError, VaultSession};
use crate::tar::{tar_bytes, tar_finish, tar_header, tar_padding};
use std::fs::{self, File};
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use studyfrog_config::app::APP_CONFIG_FILE;
use studyfrog_config::backup::{BACKUP_FORMAT, MANIFEST_FILE, Manifest, render_manifest};
mod private;
pub use private::set_private;

mod vault_prefix;
mod write_archive;

pub use vault_prefix::*;
use write_archive::*;
