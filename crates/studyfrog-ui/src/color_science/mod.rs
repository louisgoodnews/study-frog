//! Perceptual colour science for the theme (STORY-0113, `docs/specs/ui-colour-and-type.md`): Oklab and OKLCH
//! (Björn Ottosson, 2020) for choosing colours by how light they look, and the APCA lightness contrast `Lc`
//! (the WCAG 3 draft, APCA-W3 0.0.98G-4g) for checking that text on a background can be read. Pure, no crate:
//! two 3 x 3 matrices, a cube root and a handful of powers (build-vs-buy: the crates offer the same maths and a
//! dependency).

use eframe::egui::Color32;

mod oklch;
mod mix_oklab;

pub use oklch::*;
pub use mix_oklab::*;
