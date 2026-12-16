//! Colour helpers for the theme: a colour at some opacity, and two colours mixed by an opacity.

use eframe::egui::Color32;

/// A colour with some of its opacity, for tinted backgrounds.
pub fn tint(c: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), alpha)
}

/// `fg` drawn over `bg` at `alpha` (0 to 255), as an opaque colour: a tinted fill is measured as it is shown.
pub fn blend(fg: Color32, alpha: u8, bg: Color32) -> Color32 {
    let a = f32::from(alpha) / 255.0;
    let mix = |f: u8, b: u8| (f32::from(f) * a + f32::from(b) * (1.0 - a)).round() as u8;
    Color32::from_rgb(
        mix(fg.r(), bg.r()),
        mix(fg.g(), bg.g()),
        mix(fg.b(), bg.b()),
    )
}
