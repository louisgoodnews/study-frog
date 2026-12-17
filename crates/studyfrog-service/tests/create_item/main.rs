#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Creating every kind of item, stacks inside stacks, and the rule that items need a stack.

use std::fs;
use std::path::PathBuf;
use studyfrog_md::doc::{Doc, doc_meta};
use studyfrog_md::parse::parse_doc;
use studyfrog_service::create::IdSource;
use studyfrog_service::create_more::{NewItem, NewKind, create_item};
use studyfrog_service::session::{ServiceError, VaultSession, open_vault};

mod dir;
mod items_go_into_a_stack_with_tags_and_count_for_the_nearest_stack;

use dir::*;
