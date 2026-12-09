//! The catalogue sources compiled into the binary, so no locale folder is needed at run time.

use crate::catalogue::{Catalogue, load_catalogue};
use crate::error::I18nError;

/// Every embedded source as `(language tag, Fluent text)`. Adding a language adds one line here.
pub const SOURCES: &[(&str, &str)] = &[("en", include_str!("../locales/en/common.ftl"))];

/// Build the catalogue for `selected` from [`SOURCES`].
pub fn load_embedded(selected: &str) -> Result<Catalogue, I18nError> {
    load_catalogue(selected, SOURCES)
}
