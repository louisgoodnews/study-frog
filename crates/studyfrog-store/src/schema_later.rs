//! SQL of the later migrations (v4 and up), kept apart so `schema.rs` stays short.

mod v10_to_v14;
mod v15_to_v19;
mod v4_to_v9;

pub(crate) use v4_to_v9::V4;
pub(crate) use v4_to_v9::V5;
pub(crate) use v4_to_v9::V6;
pub(crate) use v4_to_v9::V7;
pub(crate) use v4_to_v9::V8;
pub(crate) use v4_to_v9::V9;
pub(crate) use v10_to_v14::V10;
pub(crate) use v10_to_v14::V11;
pub(crate) use v10_to_v14::V12;
pub(crate) use v10_to_v14::V13;
pub(crate) use v10_to_v14::V14;
pub(crate) use v15_to_v19::V15;
pub(crate) use v15_to_v19::V16;
pub(crate) use v15_to_v19::V17;
pub(crate) use v15_to_v19::V18;
pub(crate) use v15_to_v19::V19;
