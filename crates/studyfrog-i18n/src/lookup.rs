//! Lookup: the selected language, then English, then the key itself.

use std::borrow::Cow;

use fluent_bundle::{FluentArgs, FluentBundle, FluentResource};

use crate::catalogue::Catalogue;
use crate::error::I18nError;
use crate::visual::visual;

/// Text for `key` in the selected language, else in English, else `key` itself.
pub fn t<'a>(catalogue: &'a Catalogue, key: &'a str) -> Cow<'a, str> {
    resolve(catalogue, key, None).unwrap_or(Cow::Borrowed(key))
}

/// Like [`t`], with named arguments that fill the `{ $name }` placeables of the message.
pub fn t_with<'a>(catalogue: &'a Catalogue, key: &'a str, args: &FluentArgs<'_>) -> Cow<'a, str> {
    resolve(catalogue, key, Some(args)).unwrap_or(Cow::Borrowed(key))
}

/// Like [`t_with`], for string arguments given as `(name, value)` pairs, and owned: the caller builds the text it
/// needs without holding any argument.
pub fn t_args(catalogue: &Catalogue, key: &str, pairs: &[(&str, &str)]) -> String {
    let mut args = FluentArgs::new();
    for (name, value) in pairs {
        args.set(*name, *value);
    }
    t_with(catalogue, key, &args).into_owned()
}

/// Like [`t_args`], with a numeric count argument `count_name` for Fluent plural selectors plus extra string pairs.
pub fn t_count_args(
    catalogue: &Catalogue,
    key: &str,
    count_name: &str,
    count: usize,
    pairs: &[(&str, &str)],
) -> String {
    let mut args = FluentArgs::new();
    args.set(count_name, count as i64);
    for (name, value) in pairs {
        args.set(*name, *value);
    }
    t_with(catalogue, key, &args).into_owned()
}

/// Like [`t`], but a key found in neither language is an error instead of the key itself.
pub fn try_t<'a>(catalogue: &'a Catalogue, key: &'a str) -> Result<Cow<'a, str>, I18nError> {
    resolve(catalogue, key, None).ok_or_else(|| I18nError::MissingKey {
        key: key.to_owned(),
    })
}

/// The first of the selected and English bundles that has a value for `key`.
fn resolve<'a>(
    catalogue: &'a Catalogue,
    key: &str,
    args: Option<&FluentArgs<'_>>,
) -> Option<Cow<'a, str>> {
    format_at(catalogue, catalogue.selected, key, args)
        .or_else(|| format_at(catalogue, catalogue.english, key, args))
}

/// Format `key` in the bundle at `index`, if that bundle exists and has a value for it.
fn format_at<'a>(
    catalogue: &'a Catalogue,
    index: usize,
    key: &str,
    args: Option<&FluentArgs<'_>>,
) -> Option<Cow<'a, str>> {
    let bundle = catalogue.bundles.get(index)?;
    let text = format_in(bundle, key, args)?;
    if catalogue.rtl.get(index) == Some(&true) {
        return Some(Cow::Owned(visual(&text)));
    }
    Some(text)
}

/// Format the value of `key` with `args`. Resolver errors (such as a missing argument) are not
/// returned: the placeholder text stays visible, as Fluent defines it.
fn format_in<'a>(
    bundle: &'a FluentBundle<FluentResource>,
    key: &str,
    args: Option<&FluentArgs<'_>>,
) -> Option<Cow<'a, str>> {
    let message = bundle.get_message(key)?;
    let pattern = message.value()?;
    let mut errors = Vec::new();
    Some(bundle.format_pattern(pattern, args, &mut errors))
}
