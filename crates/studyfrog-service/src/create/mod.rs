//! Creating stacks and cards: render through `studyfrog-md`, write a new file (never overwriting),
//! reindex, and describe the vault again.

mod card;
mod check;
mod defaults;
mod ids;
mod names;
mod stack;
mod write;

pub use card::{NewCard, create_card, default_card_title, write_card};
pub(crate) use check::{check_title, invalid, render_error};
pub(crate) use defaults::with_new_defaults;
pub(crate) use ids::meta;
pub use ids::{IdSource, fresh_id_source};
pub use names::slug;
pub(crate) use names::unique_name;
pub use stack::create_stack;
pub use write::{refresh, write_new};
