#![allow(dead_code, clippy::unwrap_used, clippy::expect_used)] // shared test helpers
//! Analytics with numbers in them (EPIC-034), for the report screens.

use studyfrog_core::uid::Uid;

mod chronotype;
mod figures;
#[allow(unused_imports)]
pub use chronotype::*;
#[allow(unused_imports)]
pub use figures::*;
