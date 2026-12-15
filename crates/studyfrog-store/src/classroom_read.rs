//! Reads one classroom session back from its rows, in the order it was written.

mod assignments;
mod material;
mod people;
mod rows;
mod session;

pub(crate) use rows::index_of;
pub(crate) use rows::query_all;
pub(crate) use session::read_session;
