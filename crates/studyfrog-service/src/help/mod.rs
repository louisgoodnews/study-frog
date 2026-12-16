//! The help pages: the supplied ones compiled into the binary and the user's own from the vault's
//! `wiki/` folder, how a link finds its page, and the search over both. Pure: no I/O here.

mod find;
mod lookup;
mod types;

pub use crate::help_pages::PAGES;
pub use find::{broken_links, search};
pub use lookup::{resolve, supplied, title_of, user_title};
pub use types::{HelpPage, Hit, MAX_HITS, PageRef, SECTIONS, Section, UserPage};
