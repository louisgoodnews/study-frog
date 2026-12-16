//! Text macros: typing `{table}` (or `{toc}`, `{code:python}`, `{color:red}` ...) in a Markdown text turns it into
//! the Markdown it stands for the moment the closing brace is typed, never earlier. A macro is a record in
//! [`MACROS`] with one free function, so adding one is adding a record. Unknown names stay as typed. Pure.

mod base;
mod expand;
mod table;

pub(crate) use base::text;
pub use base::{Expansion, Macro};
pub use expand::{expand_in, macro_before};
pub use table::MACROS;
