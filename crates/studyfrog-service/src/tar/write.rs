//! Writes the padding after a file's content and the two blocks that end an archive.

use std::io::{self, Write};

use super::header::{BLOCK, tar_header};

/// Zero bytes that bring `size` bytes of content up to a whole block.
pub fn tar_padding(w: &mut impl Write, size: u64) -> io::Result<()> {
    let rest = (size % BLOCK as u64) as usize;
    if rest > 0 {
        w.write_all(&vec![0; BLOCK - rest])?;
    }
    Ok(())
}

/// A file whose content is in memory.
pub fn tar_bytes(w: &mut impl Write, name: &str, data: &[u8], mtime: u64) -> io::Result<()> {
    tar_header(w, name, data.len() as u64, mtime)?;
    w.write_all(data)?;
    tar_padding(w, data.len() as u64)
}

/// The end of the archive: two empty blocks.
pub fn tar_finish(w: &mut impl Write) -> io::Result<()> {
    w.write_all(&[0; BLOCK * 2])
}
