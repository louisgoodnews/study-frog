//! Stylized Breviceps macrops brand mascot and companion icon (`STORY-0146`, `EPIC-081`).
//!
//! Uses only `palette_of(ui)` theme tokens and vector `egui::Painter` shapes (zero emoji).

use eframe::egui::{self, Pos2, Stroke, vec2};
use studyfrog_achieve::companion::CompanionMood;

use crate::theme::palette_of;

/// The header logo: a stylized Breviceps macrops (desert rain frog).
pub fn frog(ui: &mut egui::Ui) {
    frog_with_skin(ui, None, CompanionMood::Focused, 24.0);
}

/// Draw the vector companion frog at `size` px using theme tokens and optional `skin_id` accessory.
pub fn frog_with_skin(ui: &mut egui::Ui, skin_id: Option<&str>, mood: CompanionMood, size: f32) {
    let (rect, _) = ui.allocate_exact_size(vec2(size, size), egui::Sense::hover());
    let c = rect.center();
    let s = size / 24.0;
    let p = ui.painter();
    let pal = palette_of(ui);

    let skin_base = match skin_id {
        Some("sage-pond") => pal.alt,
        Some("aurora-frog") => pal.accent,
        _ => pal.success,
    };
    let belly_tint = pal.panel;
    let pupil_color = pal.text;
    let eye_rim = pal.surface;
    let catchlight = pal.background;

    p.circle_filled(Pos2::new(c.x - 7.5 * s, c.y + 7.5 * s), 2.2 * s, skin_base);
    p.circle_filled(Pos2::new(c.x + 7.5 * s, c.y + 7.5 * s), 2.2 * s, skin_base);

    p.add(egui::Shape::ellipse_filled(
        Pos2::new(c.x, c.y + 1.5 * s),
        vec2(9.8 * s, 8.2 * s),
        skin_base,
    ));
    p.add(egui::Shape::ellipse_filled(
        Pos2::new(c.x, c.y + 4.2 * s),
        vec2(6.5 * s, 4.2 * s),
        belly_tint,
    ));

    let eye_y = c.y - 3.2 * s;
    for side in [-1.0_f32, 1.0_f32] {
        let ex = c.x + side * 5.0 * s;
        p.circle_filled(Pos2::new(ex, eye_y), 4.2 * s, eye_rim);
        if mood == CompanionMood::Resting {
            p.line_segment(
                [
                    Pos2::new(ex - 2.6 * s, eye_y),
                    Pos2::new(ex + 2.6 * s, eye_y),
                ],
                Stroke::new(1.3 * s, pupil_color),
            );
        } else {
            p.circle_filled(Pos2::new(ex, eye_y), 3.2 * s, pupil_color);
            p.circle_filled(
                Pos2::new(ex - 1.0 * s, eye_y - 1.1 * s),
                1.1 * s,
                catchlight,
            );
        }
    }

    let mouth_y = c.y + 2.8 * s;
    p.line_segment(
        [
            Pos2::new(c.x - 2.8 * s, mouth_y + 0.5 * s),
            Pos2::new(c.x, mouth_y),
        ],
        Stroke::new(1.0 * s, pupil_color),
    );
    p.line_segment(
        [
            Pos2::new(c.x, mouth_y),
            Pos2::new(c.x + 2.8 * s, mouth_y + 0.5 * s),
        ],
        Stroke::new(1.0 * s, pupil_color),
    );

    draw_accessory(p, c, s, skin_id, &pal);
}

/// Paints the accessory of the chosen logo skin, such as a scholar cap, a wizard hat or a golden crown, at the logo position.
fn draw_accessory(
    p: &egui::Painter,
    c: Pos2,
    s: f32,
    skin_id: Option<&str>,
    pal: &crate::theme::Palette,
) {
    match skin_id {
        Some("scholar-cap") => {
            let y = c.y - 8.2 * s;
            let pts = vec![
                Pos2::new(c.x, y - 3.2 * s),
                Pos2::new(c.x + 7.0 * s, y),
                Pos2::new(c.x, y + 2.5 * s),
                Pos2::new(c.x - 7.0 * s, y),
            ];
            p.add(egui::Shape::convex_polygon(pts, pal.accent, Stroke::NONE));
        }
        Some("wizard-hat") => {
            let y = c.y - 7.5 * s;
            let pts = vec![
                Pos2::new(c.x, y - 7.0 * s),
                Pos2::new(c.x + 6.5 * s, y),
                Pos2::new(c.x - 6.5 * s, y),
            ];
            p.add(egui::Shape::convex_polygon(pts, pal.accent, Stroke::NONE));
        }
        Some("golden-crown") => {
            let y = c.y - 7.5 * s;
            let pts = vec![
                Pos2::new(c.x - 5.5 * s, y),
                Pos2::new(c.x - 5.5 * s, y - 4.5 * s),
                Pos2::new(c.x - 2.0 * s, y - 2.0 * s),
                Pos2::new(c.x, y - 5.0 * s),
                Pos2::new(c.x + 2.0 * s, y - 2.0 * s),
                Pos2::new(c.x + 5.5 * s, y - 4.5 * s),
                Pos2::new(c.x + 5.5 * s, y),
            ];
            p.add(egui::Shape::convex_polygon(pts, pal.warning, Stroke::NONE));
        }
        _ => {}
    }
}
