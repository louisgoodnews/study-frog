//! The search bar of the library: filter fields (Standard) or a query (Query), and the way between them. Pure.

use studyfrog_core::item_key::is_key;
use studyfrog_core::plan::ItemKind;
use studyfrog_core::priority::Priority;
use studyfrog_core::query::{Cond, Field, Op, Order, Query, QueryError, Val};
use studyfrog_core::query_complete::{apply, complete};
use studyfrog_core::query_parse::parse_query;
use studyfrog_core::query_print::print_query;
use studyfrog_core::status::Status;
use crate::state::{Notice, NoticeKind, State};

mod searchmode;
mod to_standard_mode;

pub use searchmode::*;
pub use to_standard_mode::*;
