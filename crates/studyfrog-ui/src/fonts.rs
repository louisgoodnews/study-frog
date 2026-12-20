//! The fonts the window draws text with: egui's own fonts, then Noto Sans and the Noto script fonts behind them for the
//! letters those lack, such as Vietnamese (TASK-0374, DEC-0082) and the scripts of the draft languages (DEC-0084).
//! Installed once per context, before the first text is laid out.

use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

/// Noto Sans Regular, unhinted, from notofonts/latin-greek-cyrillic release NotoSans-v2.015 (SIL OFL 1.1).
const NOTO_SANS: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Regular.ttf");

/// The Noto script fonts (SIL OFL 1.1; see `assets/fonts/NOTICE.txt`), in the order they fall back.
const SCRIPTS: &[(&str, &[u8])] = &[
    ("noto-sans-arabic", include_bytes!("../../../assets/fonts/NotoSansArabic.ttf")),
    ("noto-sans-hebrew", include_bytes!("../../../assets/fonts/NotoSansHebrew.ttf")),
    ("noto-sans-devanagari", include_bytes!("../../../assets/fonts/NotoSansDevanagari.ttf")),
    ("noto-sans-bengali", include_bytes!("../../../assets/fonts/NotoSansBengali.ttf")),
    ("noto-sans-thai", include_bytes!("../../../assets/fonts/NotoSansThai.ttf")),
];

/// The name the fallback font is registered under.
const NAME: &str = "noto-sans";

/// Install the fallback fonts into `ctx` once; later calls for the same context do nothing.
pub fn ensure(ctx: &egui::Context) {
    if ctx.data(|d| d.get_temp::<bool>(installed_id())).unwrap_or(false) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(installed_id(), true));
    let mut defs = FontDefinitions::default();
    let fallbacks = std::iter::once((NAME, NOTO_SANS)).chain(SCRIPTS.iter().copied());
    for (name, bytes) in fallbacks {
        defs.font_data
            .insert(name.to_owned(), Arc::new(FontData::from_static(bytes)));
    }
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        let list = defs.families.entry(family).or_default();
        list.extend(std::iter::once(NAME).chain(SCRIPTS.iter().map(|(n, _)| *n)).map(str::to_owned));
    }
    ctx.set_fonts(defs);
}

/// The id under which the install is remembered: the null id, as the look is (the stored type keeps them apart).
fn installed_id() -> egui::Id {
    egui::Id::NULL
}
