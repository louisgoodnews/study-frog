//! The Obsidian importer: a vault folder (or a zip of one) becomes a bundle. Folders become stacks, Markdown files become notes with
//! their front matter, wikilinks, tags and pictures; syntax StudyFrog does not support stays as text and is counted for the preview.

use crate::xfer_model::{Bundle, XStack, item, safe_folder};
use crate::xfer_obsidian_front::{count_unsupported, inline_tags, read_front, split_front};
use crate::xfer_plan::MAX_ITEMS;
use crate::xfer_zip::{Entry, MAX_ENTRY, MAX_FILES};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;
use studyfrog_core::plan::ItemKind;

mod from_entries;
mod media_dir;

pub use from_entries::*;
use media_dir::*;
