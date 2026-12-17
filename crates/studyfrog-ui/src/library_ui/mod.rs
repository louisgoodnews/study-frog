//! The library list: the rows of the vault, the columns shown, the sort and what the current stack and search let through. Pure.

use crate::effect::EffectBrowse;
use crate::msg::MsgBrowse;
use crate::msg::MsgVault;
use studyfrog_core::query::Order;
use studyfrog_core::query_eval::{Row, run_filtered};
use studyfrog_service::library_rows::LibraryItem;
use crate::effect::Effect;
use crate::state::{Selection, State};
pub use crate::library_columns::{
    COLUMNS, Column, DEFAULT_COLUMNS, cell, column_field, column_label, columns_from_text,
    columns_to_text,
};
/// Applying the library's messages to the state.
mod apply;
use apply::apply;

mod librarystate;
mod search_key;

pub use librarystate::*;
pub use search_key::*;
