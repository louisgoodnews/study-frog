//! Suggestions while a query is typed: field names, operators, values and keywords that fit what comes next.

mod apply;
mod candidates;
mod complete;
mod completion;

pub use apply::apply;
pub use complete::complete;
pub use completion::Completion;
