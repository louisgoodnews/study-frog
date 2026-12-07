#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! High-contrast APCA targets for `item_surface` and `page_fill` across all 24 palettes.

use studyfrog_core::appearance::ACCENT_LIST;
use studyfrog_core::item_color::PALETTE;
use studyfrog_ui::color_science::apca_abs;
use studyfrog_ui::item_look::{is_high_contrast, item_surface, page_fill};
use studyfrog_ui::theme::{Look, palette_with};

#[test]
fn item_surface_and_page_fill_enforce_high_contrast_apca_targets() {
    let extreme = [
        "#000000", "#FFFFFF", "#123456", "#FFFF00", "#00FF00", "#FF00FF", "#FF0000", "#0000FF",
    ];
    let tints: Vec<&str> = PALETTE.iter().map(|(w, _, _)| *w).chain(extreme).collect();
    for dark in [false, true] {
        for high_contrast in [false, true] {
            for accent in ACCENT_LIST {
                let look = Look {
                    accent,
                    high_contrast,
                };
                let p = palette_with(dark, look);
                assert_eq!(is_high_contrast(&p), high_contrast);
                let (text_goal, weak_goal, accent_goal) = if high_contrast {
                    (90.0, 75.0, 60.0)
                } else {
                    (75.0, 58.0, 45.0)
                };
                for t in &tints {
                    let page = page_fill(&p, dark, Some(t)).unwrap();
                    let row = item_surface(
                        p.surface,
                        &[p.text, p.text_weak, p.accent],
                        Some(t),
                        dark,
                        high_contrast,
                    )
                    .unwrap();
                    for (kind, bg) in [("page_fill", page), ("item_surface", row)] {
                        let lc_text = apca_abs(p.text, bg);
                        let lc_weak = apca_abs(p.text_weak, bg);
                        let lc_accent = apca_abs(p.accent, bg);
                        assert!(lc_text >= text_goal, "{kind} {t} {look:?}: {lc_text}");
                        assert!(lc_weak >= weak_goal, "{kind} {t} {look:?}: {lc_weak}");
                        assert!(lc_accent >= accent_goal, "{kind} {t} {look:?}: {lc_accent}");
                    }
                }
            }
        }
    }
}
