//! Turns the option names a library node holds into the option indices that `prompt_with` takes (DEC-0106 R3).

use std::collections::BTreeMap;

use studyfrog_core::prompt_graph::GraphError;

use crate::prompts_meta::params_of;

/// The (key, option index) pairs for the picks of the library prompt `id` on node `node`. A key the prompt does not
/// have, or an option name that the key does not offer, is `GraphError::UnknownOption`.
pub(super) fn resolve_picks<'a>(
    node: &str,
    id: &str,
    picks: &'a BTreeMap<String, String>,
) -> Result<Vec<(&'a str, usize)>, GraphError> {
    picks
        .iter()
        .map(|(key, option)| {
            let unknown = || GraphError::UnknownOption {
                node: node.to_owned(),
                key: key.clone(),
                option: option.clone(),
            };
            let param = params_of(id)
                .iter()
                .find(|p| p.key == key.as_str())
                .ok_or_else(unknown)?;
            let at = param
                .options
                .iter()
                .position(|(name, _)| *name == option.as_str())
                .ok_or_else(unknown)?;
            Ok((key.as_str(), at))
        })
        .collect()
}
