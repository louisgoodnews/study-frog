//! The text a node contributes to a compiled prompt: a library prompt with its picks, the normalised text of a blank
//! node, or nothing for a condition, which holds a rule and no text.

use studyfrog_core::prompt_graph::{GraphError, Node, NodeSource};

use super::picks::resolve_picks;
use crate::prompt_normalise::normalise_blank;
use crate::prompts::{PROMPTS, prompt_with};

/// The text of `node`, or `None` for a condition. Library text is not normalised; blank text is.
pub(super) fn piece_of(node: &Node) -> Result<Option<String>, GraphError> {
    match &node.source {
        NodeSource::Library { id, picks } => {
            let source = PROMPTS
                .iter()
                .find(|p| p.id == id.as_str())
                .ok_or_else(|| GraphError::UnknownLibraryPrompt(id.clone()))?;
            let chosen = resolve_picks(&node.id, id, picks)?;
            Ok(Some(prompt_with(source, &chosen).text))
        }
        NodeSource::Blank(text) => Ok(Some(normalise_blank(text))),
        NodeSource::Rule(_) => Ok(None),
    }
}
