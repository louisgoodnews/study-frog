//! Looking for what the user could import: Obsidian vaults (from Obsidian's own list of vaults), Anki packages
//! (`.apkg` files in the usual folders) and Anki profiles. Read-only: a name, a path and a count, nothing more.
//! The directories are passed in, so this stays pure.

use std::fs;
use std::path::{Path, PathBuf};

mod foundkind;
mod packages;

pub use foundkind::*;
pub use packages::*;
