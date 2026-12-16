//! Puts the chosen options of a prompt into its text, replacing each `{{key}}` marker.

use super::params::{PromptParam, params_of};

/// The text put into the prompt for `param`: the picked option, else the first. `picks` holds
/// (key, option index).
fn chosen_text(param: &PromptParam, picks: &[(&str, usize)]) -> &'static str {
    let at = picks
        .iter()
        .find(|(key, _)| *key == param.key)
        .map_or(0, |(_, at)| *at);
    param
        .options
        .get(at)
        .or(param.options.first())
        .map_or("", |(_, text)| text)
}

/// `text` of the prompt `id` with every `{{key}}` of its parameters replaced.
pub fn fill_params(id: &str, text: &str, picks: &[(&str, usize)]) -> String {
    params_of(id).iter().fold(text.to_owned(), |text, param| {
        text.replace(&format!("{{{{{}}}}}", param.key), chosen_text(param, picks))
    })
}
