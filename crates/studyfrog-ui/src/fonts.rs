//! The fonts the window draws text with: egui's own fonts, and Noto Sans behind them for the letters those lack,
//! such as Vietnamese (TASK-0374, DEC-0082). Installed once per context, before the first text is laid out.

use std::sync::Arc;

use eframe::egui::{self, FontData, FontDefinitions, FontFamily};

/// Noto Sans Regular, unhinted, from notofonts/latin-greek-cyrillic release NotoSans-v2.015 (SIL OFL 1.1).
const NOTO_SANS: &[u8] = include_bytes!("../../../assets/fonts/NotoSans-Regular.ttf");

/// The name the fallback font is registered under.
const NAME: &str = "noto-sans";

/// Install the fallback font into `ctx` once; later calls for the same context do nothing.
pub fn ensure(ctx: &egui::Context) {
    if ctx.data(|d| d.get_temp::<bool>(installed_id())).unwrap_or(false) {
        return;
    }
    ctx.data_mut(|d| d.insert_temp(installed_id(), true));
    let mut defs = FontDefinitions::default();
    defs.font_data
        .insert(NAME.to_owned(), Arc::new(FontData::from_static(NOTO_SANS)));
    for family in [FontFamily::Proportional, FontFamily::Monospace] {
        defs.families
            .entry(family)
            .or_default()
            .push(NAME.to_owned());
    }
    ctx.set_fonts(defs);
}

/// The id under which the install is remembered: the null id, as the look is (the stored type keeps them apart).
fn installed_id() -> egui::Id {
    egui::Id::NULL
}
