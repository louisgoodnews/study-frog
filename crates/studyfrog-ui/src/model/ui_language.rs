//! The interface language (TASK-0371): the catalogue in use, rebuilt once a frame when the `language` setting or the
//! operating system's locale changed, and the message of the picker. The catalogue is built from sources passed in.

use std::borrow::Cow;
use std::cell::OnceCell;
use std::fmt;
use std::rc::Rc;

use studyfrog_i18n::embedded::{SOURCES, load_embedded};
use studyfrog_i18n::{AUTO, Catalogue, load_catalogue, requested_tag, t, t_args, t_count_args};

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

/// Whether the interface language is written right to left; `false` until a catalogue is built.
pub fn rtl(lang: &LangState) -> bool {
    lang.catalogue
        .as_ref()
        .is_some_and(|built| studyfrog_i18n::is_selected_rtl(&built.0))
}

/// Runs `f` with the cached English embedded catalogue on the UI thread when available.
pub(crate) fn with_english<R>(f: impl FnOnce(&Catalogue) -> R) -> Option<R> {
    thread_local! {
        static EN: OnceCell<Option<Catalogue>> = const { OnceCell::new() };
    }
    EN.with(|c| c.get_or_init(|| load_embedded("en").ok()).as_ref().map(f))
}

/// Resolves with the English fallback when `lang` still uses the embedded `SOURCES`.
fn fallback(lang: &LangState, f: impl FnOnce(&Catalogue) -> String) -> Option<String> {
    (std::ptr::eq(lang.sources, SOURCES) || lang.sources.len() == SOURCES.len())
        .then(|| with_english(f))
        .flatten()
}

/// The text of `key` in the language in use; English fallback or key before sync.
pub fn label<'a>(lang: &'a LangState, key: &'a str) -> Cow<'a, str> {
    match &lang.catalogue {
        Some(b) => t(&b.0, key),
        None => fallback(lang, |c| t(c, key).into_owned()).map_or(Cow::Borrowed(key), Cow::Owned),
    }
}

/// The text of `key` with named string arguments (`(name, value)` pairs); English fallback or key before sync.
pub fn label_args(lang: &LangState, key: &str, pairs: &[(&str, &str)]) -> String {
    match &lang.catalogue {
        Some(b) => t_args(&b.0, key, pairs),
        None => fallback(lang, |c| t_args(c, key, pairs)).unwrap_or_else(|| key.to_owned()),
    }
}

/// The text of `key` with a numeric count argument and extra string arguments; English fallback or key before sync.
pub fn label_count_args(
    lang: &LangState,
    key: &str,
    count_name: &str,
    count: usize,
    pairs: &[(&str, &str)],
) -> String {
    match &lang.catalogue {
        Some(b) => t_count_args(&b.0, key, count_name, count, pairs),
        None => fallback(lang, |c| t_count_args(c, key, count_name, count, pairs))
            .unwrap_or_else(|| key.to_owned()),
    }
}

/// Bring the catalogue up to date with the setting and the OS locale. It builds only when one of them changed.
pub fn sync(lang: &mut LangState, setting: Option<&str>) {
    if lang.built_for.as_ref().is_some_and(|(s, os)| {
        s.as_deref() == setting && os.as_deref() == lang.os_locale.as_deref()
    }) {
        return;
    }
    let tag = requested_tag(setting.unwrap_or(AUTO), lang.os_locale.as_deref());
    lang.catalogue = load_catalogue(&tag, lang.sources)
        .or_else(|_| load_catalogue("en", lang.sources))
        .ok()
        .map(|catalogue| Built(Rc::new(catalogue)));
    lang.built_for = Some((setting.map(str::to_owned), lang.os_locale.clone()));
}

/// Use other catalogue sources from the next frame on (tests add a second language this way).
pub fn use_sources(lang: &mut LangState, sources: &'static [(&'static str, &'static str)]) {
    lang.sources = sources;
    lang.catalogue = None;
    lang.built_for = None;
}

/// Store the language chosen and save the app settings; the labels change on the next frame.
pub fn update(state: &mut State, LanguageMsg::Choose(tag): LanguageMsg) -> Vec<Effect> {
    if state.app.language == tag {
        return Vec::new();
    }
    state.app.language = tag;
    let save = Effect::Vault(EffectVault::SaveAppSettings(state.app.clone()));
    vec![save]
}
