//! The verified-model record (DEC-0103): what the application keeps once the approved hash of the handwriting
//! weights has matched, and the rule that says whether a later Convert may skip the hash. Plain data and a pure
//! rule; the file reads that fill the record live in `studyfrog-candle`.

use std::path::{Path, PathBuf};

/// How long after a file's change time a check is still racy, in nanoseconds. A change inside the clock's
/// granularity may leave the change time as it was, so a check that ran this close to it is not trusted (DEC-0103).
pub const RACY_WINDOW_NS: i64 = 2_000_000_000;

/// The file's identity and times at one moment: length, device, inode, modification and change time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fingerprint {
    /// The length in bytes.
    pub len: u64,
    /// The device the file is on.
    pub dev: u64,
    /// The inode number on that device.
    pub ino: u64,
    /// The modification time, in nanoseconds since the Unix epoch.
    pub mtime_ns: i64,
    /// The change time, in nanoseconds since the Unix epoch. A write or a metadata change moves it.
    pub ctime_ns: i64,
}

/// A check of the approved hash that matched: the file read, the hash, the fingerprint of the bytes and when it ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerifiedRecord {
    /// The weights file that was checked.
    pub path: PathBuf,
    /// The SHA-256 of the bytes that matched the approved hash, in lower-case hex.
    pub sha256: String,
    /// The fingerprint taken before the read that was hashed. `None` where the platform gives no change time, or
    /// where the file changed during the read; such a record never allows a skip.
    pub fingerprint: Option<Fingerprint>,
    /// When the check ran, in nanoseconds since the Unix epoch.
    pub verified_at_ns: i64,
}

/// Whether the hash may be skipped: the path and the current fingerprint equal the record's, and the check ran more
/// than [`RACY_WINDOW_NS`] after the file's change time. Any other case must hash the bytes that were read.
pub fn may_skip(record: &VerifiedRecord, path: &Path, current: Option<&Fingerprint>) -> bool {
    let (Some(recorded), Some(current)) = (record.fingerprint.as_ref(), current) else {
        return false;
    };
    record.path.as_path() == path
        && recorded == current
        && record.verified_at_ns > current.ctime_ns.saturating_add(RACY_WINDOW_NS)
}
