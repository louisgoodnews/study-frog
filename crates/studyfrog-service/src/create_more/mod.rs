//! Creating any kind of item in one place: stacks (also inside other stacks), notes, cards and
//! questions. Every item except a stack lives in a stack; a stack may live in another stack.

mod build;
mod checks;
mod item;
mod types;

pub use item::create_item;
pub use types::{Created, NewItem, NewKind};
