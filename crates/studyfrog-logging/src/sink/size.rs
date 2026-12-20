//! A file writer that starts a new file once the current one reaches a size limit.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Writes `<prefix>.log` in a directory and rotates it to numbered copies when it would grow past
/// the size limit.
pub struct SizeWriter {
    /// Directory that holds the files.
    dir: PathBuf,
    /// The current file's name, such as `app.log`.
    name: String,
    /// How many files are kept, the current one included. At least 1.
    keep: usize,
    /// The size at which the current file is rotated.
    max_bytes: u64,
    /// The current file, open for appending.
    file: File,
    /// The bytes in the current file.
    written: u64,
}

/// Opens the size-rotating writer for `<prefix>.log` in `dir`, creating the directory when missing.
///
/// # Errors
///
/// Returns the error when the directory or the log file cannot be created or opened.
pub fn size_writer(
    dir: &Path,
    prefix: &str,
    keep: usize,
    max_bytes: u64,
) -> io::Result<SizeWriter> {
    fs::create_dir_all(dir)?;
    let name = format!("{prefix}.log");
    let (file, written) = open_append(&dir.join(&name))?;
    Ok(SizeWriter {
        dir: dir.to_path_buf(),
        name,
        keep,
        max_bytes,
        file,
        written,
    })
}

/// Opens `path` for appending, creating it, and returns the file with its current length.
fn open_append(path: &Path) -> io::Result<(File, u64)> {
    let file = OpenOptions::new().create(true).append(true).open(path)?;
    let len = file.metadata()?.len();
    Ok((file, len))
}

/// The name of the `n`th numbered copy of `current`, such as `app.log.1`.
fn numbered_copy(current: &Path, n: usize) -> PathBuf {
    let mut name = current.as_os_str().to_owned();
    name.push(format!(".{n}"));
    PathBuf::from(name)
}

/// Moves each numbered copy up one place and the current file to `.1`, dropping the oldest copy so
/// that `keep` files remain in total.
fn shift(current: &Path, keep: usize) -> io::Result<()> {
    // The oldest copy may be missing; there is then nothing to drop.
    let _ = fs::remove_file(numbered_copy(current, keep - 1));
    for n in (1..keep - 1).rev() {
        let from = numbered_copy(current, n);
        if from.exists() {
            fs::rename(from, numbered_copy(current, n + 1))?;
        }
    }
    if current.exists() {
        fs::rename(current, numbered_copy(current, 1))?;
    }
    Ok(())
}

/// Starts an empty current file. With more than one file kept the full file is shifted to `.1`
/// first; with one file kept it is truncated.
fn rotate(writer: &mut SizeWriter) -> io::Result<()> {
    let current = writer.dir.join(&writer.name);
    if writer.keep > 1 {
        shift(&current, writer.keep)?;
    }
    writer.file = File::create(&current)?;
    writer.written = 0;
    Ok(())
}

/// Writes `buf` into the current file, first starting a new one when this write would pass the limit.
/// A file that is still empty takes the write even when it is larger than the limit.
fn write_bounded(writer: &mut SizeWriter, buf: &[u8]) -> io::Result<usize> {
    let len = u64::try_from(buf.len()).unwrap_or(u64::MAX);
    if writer.written > 0 && writer.written.saturating_add(len) > writer.max_bytes {
        rotate(writer)?;
    }
    let n = writer.file.write(buf)?;
    writer.written = writer.written.saturating_add(n as u64);
    Ok(n)
}

impl Write for SizeWriter {
    /// Delegates to [`write_bounded`].
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        write_bounded(self, buf)
    }

    /// Flushes the current file.
    fn flush(&mut self) -> io::Result<()> {
        self.file.flush()
    }
}
