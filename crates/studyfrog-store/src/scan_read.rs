//! Reading one vault file: its bytes, hash and parse. Failures become per-file errors.

use std::fs;

use studyfrog_md::doc::Doc;
use studyfrog_md::error::{ParseError, ParseErrorKind};
use studyfrog_md::parse::parse_doc;

use crate::hash::hash_bytes;
use crate::vault::VaultFile;

/// The error recorded for a file that could not be read.
pub fn read_error(reason: String) -> ParseError {
    ParseError {
        line: None,
        kind: ParseErrorKind::InvalidYaml(reason),
    }
}

/// Read a file and hash it. Read failures become a per-file error message.
pub fn read_file(file: &VaultFile) -> Result<(Vec<u8>, u64), String> {
    let bytes = fs::read(&file.abs).map_err(|e| format!("cannot read file: {e}"))?;
    let hash = hash_bytes(&bytes);
    Ok((bytes, hash))
}

/// Parse file bytes; invalid UTF-8 is a per-file error.
pub fn parse_bytes(bytes: &[u8]) -> Result<Doc, ParseError> {
    match std::str::from_utf8(bytes) {
        Ok(text) => parse_doc(text),
        Err(_) => Err(read_error("file is not valid UTF-8".to_owned())),
    }
}

/// Read, hash and parse a file.
pub fn read_and_parse(file: &VaultFile) -> (u64, Result<Doc, ParseError>) {
    match read_file(file) {
        Ok((bytes, hash)) => (hash, parse_bytes(&bytes)),
        Err(reason) => (0, Err(read_error(reason))),
    }
}
