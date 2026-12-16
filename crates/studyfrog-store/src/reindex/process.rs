//! Deciding which files to read again, and reading and parsing them.

use crate::index::FileRow;
use crate::scan::{ScannedFile, parse_bytes, read_error, read_file};
use crate::stackmap::owning_stack;
use crate::vault::VaultFile;
use std::collections::HashSet;

/// What reading one listed file produced: unchanged content to touch, or a parsed file.
pub(super) enum Processed {
    Touched(VaultFile),
    Parsed(Box<ScannedFile>),
}

/// A file needs reading when it is new, had an error, or its size or mtime moved.
pub(super) fn needs_read(file: &VaultFile, row: Option<&FileRow>) -> bool {
    row.is_none_or(|r| r.error.is_some() || r.size != file.size || r.mtime_ns != file.mtime_ns)
}

/// Read and parse one file that needs it, or keep it as touched when its content hash is unchanged.
pub(super) fn process(
    file: &VaultFile,
    row: Option<&FileRow>,
    folders: &HashSet<String>,
) -> Processed {
    let (hash, outcome) = match read_file(file) {
        Ok((_, hash)) if row.is_some_and(|r| r.error.is_none() && r.hash == hash) => {
            return Processed::Touched(file.clone());
        }
        Ok((bytes, hash)) => (hash, parse_bytes(&bytes)),
        Err(reason) => (0, Err(read_error(reason))),
    };
    let stack = owning_stack(&file.rel, folders);
    Processed::Parsed(Box::new(ScannedFile {
        file: file.clone(),
        hash,
        stack,
        outcome,
    }))
}

/// The vault-relative path of a processed file.
pub(super) fn path_of(p: &Processed) -> &str {
    match p {
        Processed::Touched(f) => &f.rel,
        Processed::Parsed(s) => &s.file.rel,
    }
}
