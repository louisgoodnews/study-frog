//! Looking up the palette of a theme: every palette is built once, and the look in use is kept in egui's memory.

use std::sync::OnceLock;

use eframe::egui::{self, Id};
use studyfrog_core::appearance::ACCENT_LIST;

use super::{Look, Palette};

/// Every palette (2 themes x 2 contrasts x 6 accents), computed once from the OKLCH tokens.
fn palettes() -> &'static [Palette] {
    static ALL: OnceLock<Vec<Palette>> = OnceLock::new();
    ALL.get_or_init(|| {
        let mut all = Vec::with_capacity(24);
        for dark in [true, false] {
            for high_contrast in [false, true] {
                for accent in ACCENT_LIST {
                    all.push(crate::theme_tokens::build(dark, high_contrast, accent));
                }
            }
        }
        all
    })
}

/// The palette for a theme with the user's accent colour and contrast.
pub fn palette_with(dark: bool, look: Look) -> Palette {
    let a = ACCENT_LIST
        .iter()
        .position(|x| *x == look.accent)
        .unwrap_or(0);
    let i = (usize::from(!dark) * 2 + usize::from(look.high_contrast)) * ACCENT_LIST.len() + a;
    palettes()[i]
}

/// The palette for the dark or the light theme with the default accent.
pub fn palette(dark: bool) -> Palette {
    palette_with(dark, Look::default())
}

/// The data is keyed by its type as well, so the null id is enough.
fn look_id() -> Id {
    Id::NULL
}

/// Remember the look for [`palette_of`].
pub(crate) fn set_look(ctx: &egui::Context, look: Look) {
    ctx.data_mut(|d| d.insert_temp(look_id(), look));
}

/// The look in use.
pub fn look_of(ctx: &egui::Context) -> Look {
    ctx.data(|d| d.get_temp::<Look>(look_id()))
        .unwrap_or_default()
}

/// The palette of the theme the given `ui` is drawn in, with the user's accent colour and contrast.
pub fn palette_of(ui: &egui::Ui) -> Palette {
    palette_with(ui.visuals().dark_mode, look_of(ui.ctx()))
}
