//! The fields of a query: their names, the operators each takes and how a value for each is read.

mod capabilities;
mod describe;
mod names;
mod ops;

pub use capabilities::{can_be_empty, can_sort, takes_in};
pub use describe::describe_ops;
pub use names::{FIELDS, field_by_name, field_name, suggest};
pub use ops::{op_symbol, ops_allowed};
