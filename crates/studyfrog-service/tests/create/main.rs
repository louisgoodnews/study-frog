#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Creating stacks and cards through the service.

use std::fs;
use std::path::PathBuf;
use studyfrog_service::create::{
    IdSource, create_card, create_stack, default_card_title, fresh_id_source, slug,
};
use studyfrog_service::session::{ServiceError, open_vault};

mod dir;
mod names_never_overwrite_and_bad_input_is_refused_with_a_reason;

use dir::*;
