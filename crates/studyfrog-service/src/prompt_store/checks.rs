//! The checks every saved prompt passes before a file is touched: its name is a file name, and it is not a built-in
//! prompt. The file path of a name, and the error of a failed file operation.

use std::io;
use std::path::{Path, PathBuf};

use studyfrog_config::prompt_graph::file_name_for;

use crate::prompts::PROMPTS;
use crate::session::ServiceError;

/// The file of the saved prompt `name` in `dir`. Refused when the name is not a file name, or when it is the name of a
/// built-in library prompt (compared without case, as Windows does).
pub(super) fn target(dir: &Path, name: &str) -> Result<PathBuf, ServiceError> {
    if PROMPTS.iter().any(|p| p.id.eq_ignore_ascii_case(name)) {
        return Err(ServiceError::Invalid(format!(
            "`{name}` is a built-in prompt and cannot be changed"
        )));
    }
    let file = file_name_for(name, "toml")
        .ok_or_else(|| ServiceError::Invalid(format!("`{name}` cannot be used as a file name")))?;
    Ok(dir.join(file))
}

/// A failed file operation, with the path it was on.
pub(super) fn io_error(path: &Path, e: io::Error) -> ServiceError {
    ServiceError::Io(format!("{}: {e}", path.display()))
}
