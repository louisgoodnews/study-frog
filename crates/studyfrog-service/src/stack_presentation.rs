//! Writing a deck's presentation choice into its `_stack.toml` (STORY-0258). The choice comes only from the user.

use studyfrog_config::retention_edit::with_setting_line;
use studyfrog_core::presentation::{Presentation, presentation_name};

use crate::session::{ServiceError, VaultInfo, VaultSession, vault_info};

/// Set `presentation` in the `_stack.toml` of the stack at `folder`, keep everything else in the file, read the
/// settings again and return the refreshed vault.
pub fn set_presentation(
    session: &mut VaultSession,
    folder: &str,
    presentation: Presentation,
) -> Result<VaultInfo, ServiceError> {
    let path = session.root.join(folder).join("_stack.toml");
    let text = std::fs::read_to_string(&path).unwrap_or_default();
    let line = format!("presentation = \"{}\"", presentation_name(presentation));
    let edited = with_setting_line(&text, "presentation", line, None);
    std::fs::write(&path, edited)
        .map_err(|e| ServiceError::Io(format!("{}: {e}", path.display())))?;
    studyfrog_store::reindex::reindex(&mut session.conn, &session.root)
        .map_err(ServiceError::Store)?;
    vault_info(&session.root, &session.conn)
}
