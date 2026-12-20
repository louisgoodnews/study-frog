//! The fingerprint of the weights file (DEC-0103): length, device, inode, modification and change time. The change
//! time is read on Unix only; elsewhere there is no fingerprint, so every check hashes the bytes.

use std::path::Path;

use studyfrog_slm::verified::Fingerprint;

/// The fingerprint of the file at `path`, or `None` where the platform gives no change time.
pub fn fingerprint(path: &Path) -> std::io::Result<Option<Fingerprint>> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = std::fs::metadata(path)?;
        Ok(Some(Fingerprint {
            len: meta.len(),
            dev: meta.dev(),
            ino: meta.ino(),
            mtime_ns: nanos(meta.mtime(), meta.mtime_nsec()),
            ctime_ns: nanos(meta.ctime(), meta.ctime_nsec()),
        }))
    }
    #[cfg(not(unix))]
    {
        let _ = path;
        Ok(None)
    }
}

/// Whole seconds and the nanoseconds beyond them, as one count of nanoseconds since the Unix epoch.
#[cfg(unix)]
fn nanos(secs: i64, nsec: i64) -> i64 {
    secs.saturating_mul(1_000_000_000).saturating_add(nsec)
}
