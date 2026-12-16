//! Reads a tar archive: the header of each entry, and the content of each file.

use std::io::{self, Read, Write};

use super::header::BLOCK;

/// The name and size of the next file of an archive.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TarEntry {
    /// Full path inside the archive.
    pub name: String,
    /// Content length in bytes.
    pub size: u64,
}

/// The text in a header field, up to its first zero byte.
fn text_of(field: &[u8]) -> String {
    let end = field.iter().position(|b| *b == 0).unwrap_or(field.len());
    String::from_utf8_lossy(&field[..end]).into_owned()
}

/// The number in an octal header field; a field that is not a number is an error.
fn number_of(field: &[u8]) -> io::Result<u64> {
    let text = text_of(field);
    u64::from_str_radix(text.trim(), 8).map_err(|_| {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "a number in the archive is not valid",
        )
    })
}

/// Read the next header; `None` at the end of the archive. Entries that are not regular files are
/// an error (a backup never contains them).
pub fn tar_next(r: &mut impl Read) -> io::Result<Option<TarEntry>> {
    let mut h = [0_u8; BLOCK];
    r.read_exact(&mut h)?;
    if h.iter().all(|b| *b == 0) {
        return Ok(None);
    }
    let mut check = h;
    check[148..156].copy_from_slice(b"        ");
    let sum: u64 = check.iter().map(|b| u64::from(*b)).sum();
    if number_of(&h[148..156])? != sum {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the archive is damaged (a header does not add up)",
        ));
    }
    if !matches!(h[156], b'0' | 0) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "the archive holds something other than files",
        ));
    }
    let (prefix, name) = (text_of(&h[345..500]), text_of(&h[0..100]));
    let name = if prefix.is_empty() {
        name
    } else {
        format!("{prefix}/{name}")
    };
    Ok(Some(TarEntry {
        name,
        size: number_of(&h[124..136])?,
    }))
}

/// Copy the content of `entry` to `w` and skip its padding.
pub fn tar_copy(r: &mut impl Read, entry: &TarEntry, w: &mut impl Write) -> io::Result<()> {
    let copied = io::copy(&mut r.take(entry.size), w)?;
    if copied != entry.size {
        return Err(io::Error::new(
            io::ErrorKind::UnexpectedEof,
            "the archive ends in the middle of a file",
        ));
    }
    let rest = (entry.size % BLOCK as u64) as usize;
    if rest > 0 {
        io::copy(&mut r.take((BLOCK - rest) as u64), &mut io::sink())?;
    }
    Ok(())
}
