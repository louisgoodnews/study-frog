//! The catalogue sources compiled into the binary, so no locale folder is needed at run time.

use crate::catalogue::{Catalogue, load_catalogue};
use crate::error::I18nError;

/// Every embedded source as `(language tag, Fluent text)`. A language with several files joins them with `concat!`,
/// each file at most 300 lines; adding a language adds one line here.
pub const SOURCES: &[(&str, &str)] = &[(
    "en",
    concat!(
        include_str!("../locales/en/common.ftl"),
        include_str!("../locales/en/convert.ftl"),
        include_str!("../locales/en/achievements.ftl"),
        include_str!("../locales/en/home.ftl"),
        include_str!("../locales/en/setup.ftl"),
        include_str!("../locales/en/setup-review.ftl"),
        include_str!("../locales/en/shell.ftl"),
        include_str!("../locales/en/wizard.ftl"),
        include_str!("../locales/en/wizard-pull.ftl"),
    ),
)];

/// Build the catalogue for `selected` from [`SOURCES`].
pub fn load_embedded(selected: &str) -> Result<Catalogue, I18nError> {
    load_catalogue(selected, SOURCES)
}
