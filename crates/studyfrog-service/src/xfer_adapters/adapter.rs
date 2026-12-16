//! The records an importer is described by: the adapter and the sample file it ships with.

use crate::xfer_model::Bundle;

/// A format the app can read.
#[derive(Debug, Clone, Copy)]
pub struct Adapter {
    /// The name shown in the preview.
    pub name: &'static str,
    /// The file extensions it reads, lower case.
    pub extensions: &'static [&'static str],
    /// What the file has to look like, in plain words (shown in the dialog, the help and the prompts).
    pub layout: &'static str,
    /// A small file that follows the layout, when it is text.
    pub example: Option<Example>,
    /// Bytes to a bundle, or why the file cannot be read.
    pub read: fn(&[u8]) -> Result<Bundle, String>,
}

/// A sample file that an importer reads.
#[derive(Debug, Clone, Copy)]
pub struct Example {
    /// Its file name.
    pub file: &'static str,
    /// Its text.
    pub text: &'static str,
}
