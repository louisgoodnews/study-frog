//! The dry run of an import: what would be created, what exists already and what fails. Nothing is written.

use crate::create::default_card_title;
use crate::document::load_document;
use crate::session::{ServiceError, VaultSession};
use crate::xfer_model::{Bundle, XItem, safe_folder};
use std::collections::HashMap;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::uid::Uid;
use studyfrog_md::doc::Doc;
use studyfrog_store::item_meta::load_item_meta;
use studyfrog_store::stackmap::STACK_FILE;

mod find;
mod max_items;

pub use find::*;
pub use max_items::*;
