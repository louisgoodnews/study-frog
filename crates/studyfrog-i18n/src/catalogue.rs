//! The catalogue: one bundle per language, built once.

use fluent_bundle::{FluentBundle, FluentResource};
use unic_langid::LanguageIdentifier;

use crate::bundle::build_bundle;
use crate::error::I18nError;
use crate::negotiate::{choose, parse_tag};
use crate::visual::is_rtl;

/// Every language bundle, the index of the selected language and the index of English.
///
/// Not `Send`: the default Fluent bundle keeps its memoizer in a `RefCell`. The UI thread owns it.
pub struct Catalogue {
    /// One bundle per source, in the order the sources were given.
    pub(crate) bundles: Vec<FluentBundle<FluentResource>>,
    /// Index of the language lookups try first.
    pub(crate) selected: usize,
    /// Index of the English bundle, the second step of the fallback.
    pub(crate) english: usize,
    /// Whether each bundle's language is written right to left; its text is put in visual order.
    pub(crate) rtl: Vec<bool>,
}

/// Build a catalogue from `(language tag, Fluent text)` pairs. `selected` picks the language
/// (see [`choose`]); English must be among the sources.
pub fn load_catalogue(selected: &str, sources: &[(&str, &str)]) -> Result<Catalogue, I18nError> {
    let wanted = parse_tag(selected)?;
    let languages = sources
        .iter()
        .map(|(tag, _)| parse_tag(tag))
        .collect::<Result<Vec<LanguageIdentifier>, I18nError>>()?;
    let english_tag = parse_tag("en")?;
    let english = languages
        .iter()
        .position(|language| language.language == english_tag.language)
        .ok_or(I18nError::NoEnglish)?;
    let selected = choose(&languages, &wanted, english);
    let rtl = languages
        .iter()
        .map(|language| is_rtl(language.language.as_str()))
        .collect();
    let bundles = languages
        .into_iter()
        .zip(sources)
        .map(|(language, (_, text))| build_bundle(language, text))
        .collect::<Result<Vec<_>, I18nError>>()?;
    Ok(Catalogue {
        bundles,
        selected,
        english,
        rtl,
    })
}

impl Catalogue {
    /// Whether the language lookups use is written right to left (its text is shown in visual order).
    pub fn is_rtl(&self) -> bool {
        self.rtl.get(self.selected) == Some(&true)
    }
}
