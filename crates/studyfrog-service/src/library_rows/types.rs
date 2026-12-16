//! The library item: an item with the row a query sees, and what each stack that holds it makes of it.

use studyfrog_core::query_eval::Row;
use studyfrog_core::uid::Uid;

use crate::fam_refs::RefView;

/// An item of the library with the row the query language sees.
#[derive(Debug, Clone, PartialEq)]
pub struct LibraryItem {
    /// The item.
    pub uid: Uid,
    /// What a query can ask about it.
    pub row: Row,
    /// What each stack that holds it makes of it; the row's familiarity is their average.
    pub references: Vec<RefView>,
    /// Its colour (a palette word or `#RRGGBB`), if it has one.
    pub color: Option<String>,
}
