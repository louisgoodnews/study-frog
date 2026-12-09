//! Builds one Fluent bundle from one `.ftl` source.

use fluent_bundle::{FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

use crate::error::I18nError;

/// Parse `text` as Fluent and bundle it for `language`. A parse error is returned, never a panic.
pub fn build_bundle(
    language: LanguageIdentifier,
    text: &str,
) -> Result<FluentBundle<FluentResource>, I18nError> {
    let tag = language.to_string();
    let resource =
        FluentResource::try_new(text.to_owned()).map_err(|(_, errors)| I18nError::Parse {
            language: tag.clone(),
            errors,
        })?;
    let mut bundle = FluentBundle::new(vec![language]);
    // No bidi isolation marks around placeables: the text on screen is the text in the catalogue (TASK-0373).
    bundle.set_use_isolating(false);
    bundle
        .add_resource(resource)
        .map_err(|errors| I18nError::Bundle {
            language: tag,
            message: errors
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
                .join("; "),
        })?;
    Ok(bundle)
}
