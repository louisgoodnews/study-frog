//! The catalogue sources compiled into the binary, so no locale folder is needed at run time.

use crate::catalogue::{Catalogue, load_catalogue};
use crate::error::I18nError;

/// One language's source as `(tag, Fluent text)`: the nine `.ftl` files under `locales/<tag>/`, joined in order.
/// Every language has the same file names, so a new language is one `language!` line in [`SOURCES`].
macro_rules! language {
    ($tag:literal) => {
        (
            $tag,
            concat!(
                include_str!(concat!("../locales/", $tag, "/common.ftl")),
                include_str!(concat!("../locales/", $tag, "/convert.ftl")),
                include_str!(concat!("../locales/", $tag, "/achievements.ftl")),
                include_str!(concat!("../locales/", $tag, "/home.ftl")),
                include_str!(concat!("../locales/", $tag, "/setup.ftl")),
                include_str!(concat!("../locales/", $tag, "/setup-review.ftl")),
                include_str!(concat!("../locales/", $tag, "/shell.ftl")),
                include_str!(concat!("../locales/", $tag, "/wizard.ftl")),
                include_str!(concat!("../locales/", $tag, "/wizard-pull.ftl")),
            ),
        )
    };
}

/// Every embedded source as `(language tag, Fluent text)`. English is the source and the fallback. The Latin, Cyrillic,
/// Greek, Devanagari, Bengali, Thai, Arabic, Hebrew, Persian and Urdu drafts are not yet reviewed by a native speaker (see the language stories in `docs/planning/`).
pub const SOURCES: &[(&str, &str)] = &[
    language!("en"),
    language!("el"),
    language!("hi"),
    language!("bn"),
    language!("th"),
    language!("ar"),
    language!("he"),
    language!("fa"),
    language!("ur"),
    language!("de"),
    language!("fr"),
    language!("es"),
    language!("it"),
    language!("pt"),
    language!("nl"),
    language!("pl"),
    language!("cs"),
    language!("sk"),
    language!("hu"),
    language!("ro"),
    language!("bg"),
    language!("sv"),
    language!("da"),
    language!("nb"),
    language!("fi"),
    language!("ru"),
    language!("uk"),
    language!("tr"),
    language!("vi"),
    language!("id"),
    language!("ms"),
    language!("fil"),
    language!("sw"),
    language!("hr"),
    language!("sr"),
    language!("sl"),
    language!("lt"),
    language!("lv"),
    language!("et"),
    language!("ca"),
    language!("is"),
];

/// Build the catalogue for `selected` from [`SOURCES`].
pub fn load_embedded(selected: &str) -> Result<Catalogue, I18nError> {
    load_catalogue(selected, SOURCES)
}
