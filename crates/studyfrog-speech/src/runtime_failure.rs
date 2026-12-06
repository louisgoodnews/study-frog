//! The reason a runtime run failed, as a sentence for the user (STORY-0325). Each reason is non-empty: a missing program,
//! a missing DLL, or a non-zero exit with the first line of the runtime's error output when it printed one.

use std::io;
use std::path::Path;

/// The error code Windows gives when a DLL a program needs cannot be found (ERROR_MOD_NOT_FOUND).
pub const WINDOWS_MISSING_DLL: i32 = 126;

/// How many characters of the first error line are kept for the message.
const MAX_LINE_CHARS: usize = 300;

/// Whether a failure to start a program is a missing DLL. Only Windows reports it this way.
pub fn is_missing_dll(e: &io::Error, windows: bool) -> bool {
    windows && e.raw_os_error() == Some(WINDOWS_MISSING_DLL)
}

/// Checks that the program exists before it is started. The error names the path, which the OS error does not.
pub fn check_binary(binary: &Path) -> Result<(), io::Error> {
    if binary.is_file() {
        return Ok(());
    }
    Err(io::Error::new(
        io::ErrorKind::NotFound,
        format!("{} is not there", binary.display()),
    ))
}

/// Why a program would not start, as a sentence.
pub fn start_reason(e: &io::Error, windows: bool) -> String {
    if is_missing_dll(e, windows) {
        return format!(
            "a DLL the speech runtime needs was not found, so it cannot load; its folder is not on PATH or the runtime is incomplete ({e})"
        );
    }
    if e.kind() == io::ErrorKind::NotFound {
        return format!("the speech runtime program was not found: {e}");
    }
    format!("the speech runtime could not start: {e}")
}

/// Why a run exited with an error: its exit code and the first line of its standard error.
pub fn exit_reason(code: Option<i32>, stderr: &[u8]) -> String {
    let how = match code {
        Some(c) => format!("exit code {c}"),
        None => "no exit code, ended by a signal".to_string(),
    };
    match first_line(stderr) {
        Some(line) => format!("the speech runtime failed ({how}): {line}"),
        None => format!("the speech runtime failed ({how}) and printed no error text"),
    }
}

/// The first line of `stderr` that has text in it, trimmed and shortened; `None` when every line is blank.
pub fn first_line(stderr: &[u8]) -> Option<String> {
    String::from_utf8_lossy(stderr)
        .lines()
        .map(str::trim)
        .find(|line| !line.is_empty())
        .map(|line| line.chars().take(MAX_LINE_CHARS).collect())
}
