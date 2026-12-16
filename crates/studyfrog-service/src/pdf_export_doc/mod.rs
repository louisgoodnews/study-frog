//! Conversion of vault documents (`Doc`) into Markdown blocks with resolved wikilinks and images.

mod convert;
mod paths;
mod spans;

pub use convert::convert_doc_to_blocks;
