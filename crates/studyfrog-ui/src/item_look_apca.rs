//! APCA contrast and readability guards for item tints (`EPIC-070`, `STORY-0217`).

use eframe::egui::Color32;
use studyfrog_md::hue::HUES;

use crate::color_science::apca_abs;
use crate::item_look::{MIN_CONTRAST, contrast};
use crate::theme::Palette;
use crate::theme_hue::hue_color;

/// Whether a palette is high-contrast (`border` meets the HC divider target against `surface`).
pub fn is_high_contrast(p: &Palette) -> bool {
    apca_abs(p.border, p.surface) >= 40.0
}

/// The APCA contrast (|Lc|) a tint must leave body text (`0`), secondary text (`1`), and coloured
/// text (`2+`), unless the plain surface already has less (`docs/specs/ui-colour-and-type.md`).
pub const MIN_APCA: [f32; 3] = [75.0, 58.0, 45.0];
/// High-contrast APCA floors for body text (`0`), secondary text (`1`), and coloured text (`2+`).
pub const MIN_APCA_HC: [f32; 3] = [90.0, 75.0, 60.0];

/// Whether the tinted colour keeps the APCA floor for text index `i`.
fn apca_kept(out: Color32, surface: Color32, i: usize, t: Color32, hc: bool) -> bool {
    let floors = if hc { MIN_APCA_HC } else { MIN_APCA };
    let floor = floors[i.min(2)];
    let (now, before) = (apca_abs(t, out), apca_abs(t, surface));
    now >= floor.min(before)
}

/// Whether every text colour keeps its contrast with `out`: at least [`MIN_CONTRAST`] (WCAG 2) and
/// [`MIN_APCA`] / [`MIN_APCA_HC`] (APCA), or what it has with the plain surface if that is already less.
pub(crate) fn readable(out: Color32, surface: Color32, texts: &[Color32], hc: bool) -> bool {
    texts.iter().enumerate().all(|(i, t)| {
        contrast(out, *t) >= MIN_CONTRAST.min(contrast(surface, *t)) - 0.005
            && apca_kept(out, surface, i, *t, hc)
    })
}

/// Whether a tinted card surface keeps APCA readability for card text, status badges, and pills.
pub(crate) fn card_readable(out: Color32, p: &Palette, dark: bool) -> bool {
    let hc = is_high_contrast(p);
    if !readable(out, p.surface, &[p.text, p.text_weak], hc) {
        return false;
    }
    let keep = |fg: Color32, goal: f32| apca_abs(fg, out) >= goal.min(apca_abs(fg, p.surface));
    let coloured_goal = if hc { 60.0 } else { 45.0 };
    if [p.accent, p.success, p.warning, p.danger]
        .into_iter()
        .any(|c| !keep(c, coloured_goal))
    {
        return false;
    }
    let (text_goal, weak_goal) = if hc { (90.0, 75.0) } else { (75.0, 58.0) };
    let nested_ok = |c: Color32, alpha: u8, goal: f32| {
        let now = apca_abs(p.text, crate::theme::blend(c, alpha, out));
        let before = apca_abs(p.text, crate::theme::blend(c, alpha, p.surface));
        now >= goal.min(before)
    };
    if [p.accent, p.success, p.warning, p.danger]
        .into_iter()
        .any(|c| !nested_ok(c, 24, text_goal))
        || [p.accent, p.success, p.warning, p.danger, p.text_weak, p.alt]
            .into_iter()
            .any(|c| !nested_ok(c, 40, weak_goal))
    {
        return false;
    }
    let span_goal = if hc { 90.0 } else { 60.0 };
    HUES.into_iter()
        .all(|hue| keep(hue_color(hue, dark, hc, p), span_goal))
}
