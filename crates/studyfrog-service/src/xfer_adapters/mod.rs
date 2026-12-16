//! The format adapters: a file or folder is read into a bundle by the adapter for its kind. A new format is one more record here
//! (see `docs/EXTENDING.md`); nothing else in the app changes.

mod adapter;
mod lookup;
mod readers;
mod source;
mod table;

pub use crate::xfer_layouts::{CSV_LAYOUT, OBSIDIAN_LAYOUT};
pub use adapter::{Adapter, Example};
pub use lookup::{adapter_for, describe_input, is_csv_path};
pub use source::{read_csv_source, read_source};
pub use table::ADAPTERS;
