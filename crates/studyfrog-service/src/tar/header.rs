//! The header record of a tar file: its fields and the split of a long name.

use std::io::{self, Write};

/// Size of a tar block: headers and content are padded to whole blocks.
pub(super) const BLOCK: usize = 512;

/// The octal text of `value` in a field of `width` bytes, with a terminating zero.
fn octal(value: u64, width: usize) -> Vec<u8> {
    let mut text = format!("{value:0w$o}", w = width - 1).into_bytes();
    text.push(0);
    text
}

/// Copies `bytes` into the header at offset `at`.
fn put(header: &mut [u8; BLOCK], at: usize, bytes: &[u8]) {
    header[at..at + bytes.len()].copy_from_slice(bytes);
}

/// Where to cut `name` into a prefix (at most 155 bytes) and a name (at most 100), if it must be.
fn split_name(name: &str) -> io::Result<(&str, &str)> {
    if name.len() <= 100 {
        return Ok(("", name));
    }
    let too_long = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            format!("the path is too long for a backup: {name}"),
        )
    };
    name.match_indices('/')
        .map(|(i, _)| (&name[..i], &name[i + 1..]))
        .find(|(prefix, rest)| prefix.len() <= 155 && rest.len() <= 100)
        .ok_or_else(too_long)
}

/// Write the header of a file of `size` bytes; its content (and padding) must follow.
pub fn tar_header(w: &mut impl Write, name: &str, size: u64, mtime: u64) -> io::Result<()> {
    let (prefix, base) = split_name(name)?;
    let mut h = [0_u8; BLOCK];
    put(&mut h, 0, base.as_bytes());
    put(&mut h, 100, &octal(0o644, 8));
    put(&mut h, 108, &octal(0, 8));
    put(&mut h, 116, &octal(0, 8));
    put(&mut h, 124, &octal(size, 12));
    put(&mut h, 136, &octal(mtime, 12));
    put(&mut h, 148, b"        ");
    h[156] = b'0';
    put(&mut h, 257, b"ustar\0");
    put(&mut h, 263, b"00");
    put(&mut h, 345, prefix.as_bytes());
    let sum: u32 = h.iter().map(|b| u32::from(*b)).sum();
    put(&mut h, 148, &octal(u64::from(sum), 7));
    h[155] = b' ';
    w.write_all(&h)
}
