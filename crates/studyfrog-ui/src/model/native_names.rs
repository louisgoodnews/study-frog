//! The names of the catalogue languages as their speakers write them, for the language picker.

/// The name of each catalogue language, by tag. A tag not listed here is shown as its tag.
const NAMES: &[(&str, &str)] = &[
    ("en", "English"),
    ("el", "Ελληνικά"),
    ("hi", "हिन्दी"),
    ("bn", "বাংলা"),
    ("th", "ไทย"),
    ("ar", "العربية"),
    ("he", "עברית"),
    ("fa", "فارسی"),
    ("ur", "اردو"),
    ("de", "Deutsch"),
    ("fr", "Français"),
    ("es", "Español"),
    ("it", "Italiano"),
    ("pt", "Português"),
    ("nl", "Nederlands"),
    ("pl", "Polski"),
    ("cs", "Čeština"),
    ("sk", "Slovenčina"),
    ("hu", "Magyar"),
    ("ro", "Română"),
    ("bg", "Български"),
    ("sv", "Svenska"),
    ("da", "Dansk"),
    ("nb", "Norsk bokmål"),
    ("fi", "Suomi"),
    ("ru", "Русский"),
    ("uk", "Українська"),
    ("sr", "Српски"),
    ("tr", "Türkçe"),
    ("vi", "Tiếng Việt"),
    ("id", "Bahasa Indonesia"),
    ("ms", "Bahasa Melayu"),
    ("fil", "Filipino"),
    ("sw", "Kiswahili"),
    ("hr", "Hrvatski"),
    ("sl", "Slovenščina"),
    ("lt", "Lietuvių"),
    ("lv", "Latviešu"),
    ("et", "Eesti"),
    ("ca", "Català"),
    ("is", "Íslenska"),
    ("zh-Hans", "简体中文"),
    ("zh-Hant", "繁體中文"),
    ("ja", "日本語"),
    ("ko", "한국어"),
];

/// The name of a language for the picker, as its speakers write it; a tag without a name is shown as it is.
pub fn native_name(tag: &str) -> &str {
    NAMES
        .iter()
        .find(|(known, _)| *known == tag)
        .map_or(tag, |(_, name)| name)
}
