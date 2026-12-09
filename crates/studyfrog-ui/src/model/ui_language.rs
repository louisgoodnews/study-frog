//! The interface language (TASK-0371): the catalogue in use, rebuilt once a frame when the `language` setting or the
//! operating system's locale changed, and the message of the picker. The catalogue is built from sources passed in.

use std::borrow::Cow;
use std::fmt;
use std::rc::Rc;

use studyfrog_core::settings::AppSettings;
use studyfrog_i18n::embedded::SOURCES;
use studyfrog_i18n::{AUTO, Catalogue, load_catalogue, requested_tag, t, t_args};

use crate::effect::{Effect, EffectVault};
use crate::state::State;

/// A built catalogue, shared by reference count so the state stays cloneable.
#[derive(Clone)]
pub struct Built(pub Rc<Catalogue>);

impl fmt::Debug for Built {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Catalogue")
    }
}

impl PartialEq for Built {
    fn eq(&self, other: &Self) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }
}

/// The catalogue in use and what it was built for.
#[derive(Debug, Clone, PartialEq)]
pub struct LangState {
    /// The catalogue; `None` until the first frame builds it, when lookups give the keys themselves.
    pub catalogue: Option<Built>,
    /// The `language` setting and the OS locale the catalogue was built for.
    pub built_for: Option<(Option<String>, Option<String>)>,
    /// The catalogue sources: the built-in table, unless a test gives another.
    pub sources: &'static [(&'static str, &'static str)],
    /// The operating system's locale, read once at start-up (`None` when it cannot be read).
    pub os_locale: Option<String>,
}

impl Default for LangState {
    fn default() -> Self {
        Self {
            catalogue: None,
            built_for: None,
            sources: SOURCES,
            os_locale: None,
        }
    }
}

/// What the user did in the language picker.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LanguageMsg {
    /// A language tag, or `None` to follow the operating system.
    Choose(Option<String>),
}

/// The operating system's locale as a tag, or `None` when the system names none.
pub fn system_locale() -> Option<String> {
    sys_locale::get_locale()
}

/// The text of `key` in the language in use; the key itself when no catalogue is built.
pub fn label<'a>(lang: &'a LangState, key: &'a str) -> Cow<'a, str> {
    match &lang.catalogue {
        Some(built) => t(&built.0, key),
        None => Cow::Borrowed(key),
    }
}

/// The text of `key` with named string arguments (`(name, value)` pairs); the key itself when no catalogue is built.
pub fn label_args(lang: &LangState, key: &str, pairs: &[(&str, &str)]) -> String {
    match &lang.catalogue {
        Some(built) => t_args(&built.0, key, pairs),
        None => key.to_owned(),
    }
}

/// The name of a language for the picker, as its speakers write it; a tag without a name is shown as it is.
pub fn native_name(tag: &str) -> &str {
    match tag {
        "en" => "English",
        other => other,
    }
}

/// Bring the catalogue up to date with the setting and the OS locale. It builds only when one of them changed.
pub fn sync(lang: &mut LangState, setting: Option<&str>) {
    if is_built_for(lang, setting) {
        return;
    }
    let tag = requested_tag(setting.unwrap_or(AUTO), lang.os_locale.as_deref());
    lang.catalogue = build(&tag, lang.sources);
    lang.built_for = Some((setting.map(str::to_owned), lang.os_locale.clone()));
}

/// True when the catalogue in `lang` was built for this setting and this OS locale.
fn is_built_for(lang: &LangState, setting: Option<&str>) -> bool {
    lang.built_for.as_ref().is_some_and(|(s, os)| {
        s.as_deref() == setting && os.as_deref() == lang.os_locale.as_deref()
    })
}

/// The catalogue for `tag`, or English when it cannot be built (the built-in English always can).
fn build(tag: &str, sources: &[(&str, &str)]) -> Option<Built> {
    load_catalogue(tag, sources)
        .or_else(|_| load_catalogue("en", sources))
        .ok()
        .map(|catalogue| Built(Rc::new(catalogue)))
}

/// Use other catalogue sources from the next frame on (tests add a second language this way).
pub fn use_sources(lang: &mut LangState, sources: &'static [(&'static str, &'static str)]) {
    lang.sources = sources;
    lang.catalogue = None;
    lang.built_for = None;
}

/// Store the language chosen and save the app settings; the labels change on the next frame.
pub fn update(state: State, msg: LanguageMsg) -> (State, Vec<Effect>) {
    let LanguageMsg::Choose(tag) = msg;
    let mut state = state;
    if state.app.language == tag {
        return (state, Vec::new());
    }
    state.app = AppSettings {
        language: tag,
        ..state.app
    };
    let save = Effect::Vault(EffectVault::SaveAppSettings(state.app.clone()));
    (state, vec![save])
}
