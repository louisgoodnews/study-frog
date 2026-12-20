//! Owner-only private files on Windows. Nothing is changed on the file itself: the keys live in
//! the user's profile folder (`%LOCALAPPDATA%`), which Windows already limits to the user, SYSTEM
//! and the Administrators group. An explicit ACL needs Win32 security calls, which the workspace
//! forbids (`unsafe_code = "forbid"`); the owner decides whether to add one (EPIC-091 question).

use std::io;
use std::path::Path;

/// Owner-only on Windows by the profile folder's own ACL: nothing is changed on the file.
pub fn secure_file(_path: &Path) -> io::Result<()> {
    Ok(())
}
