//! Offline single-select and multiple-select question synthesizers from curriculum chunks (STORY-0207). Pure.

mod multiple;
mod single;
mod statements;

pub use multiple::multiple_select_pool;
pub use single::single_select_pool;
