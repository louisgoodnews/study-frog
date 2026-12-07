#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0217: rating buttons and `kit::pill` badges meet APCA targets across all 24 palettes.

use eframe::egui::Color32;
use studyfrog_core::appearance::ACCENT_LIST;
use studyfrog_core::item_color::PALETTE;
use studyfrog_ui::color_science::apca_abs;
use studyfrog_ui::item_look::card_colors;
use studyfrog_ui::theme::style::style_of;
use studyfrog_ui::theme::{Look, blend, palette_with};

const TEXT: (f32, f32) = (75.0, 90.0);
const TEXT_WEAK: (f32, f32) = (58.0, 75.0);
const ON_ACCENT: (f32, f32) = (60.0, 75.0);
const HEX_TINTS: [&str; 11] = [
    "#4A90E2", "#D9534F", "#2E8B57", "#000000", "#FFFFFF", "#FFFF00", "#00FF00", "#FF00FF",
    "#00FFFF", "#FF0000", "#0000FF",
];

fn check_apca(fg: Color32, bg: Color32, goal: f32, what: &str) {
    let lc = apca_abs(fg, bg);
    assert!(
        lc >= goal,
        "{what}: Lc {lc:.1} < {goal} for {fg:?} on {bg:?}"
    );
}

#[test]
fn rating_buttons_and_pills_meet_apca_targets_on_plain_and_tinted_cards() {
    let tints: Vec<&str> = PALETTE
        .iter()
        .map(|(word, _, _)| *word)
        .chain(HEX_TINTS)
        .collect();
    for dark in [true, false] {
        for hc in [false, true] {
            for accent in ACCENT_LIST {
                let p = palette_with(
                    dark,
                    Look {
                        accent,
                        high_contrast: hc,
                    },
                );
                let who = format!("dark {dark}, hc {hc}, {accent:?}");
                let pick = |t: (f32, f32)| if hc { t.1 } else { t.0 };
                let rating_colors = [
                    ("danger", p.danger),
                    ("warning", p.warning),
                    ("success", p.success),
                    ("accent", p.accent),
                ];
                for (name, c) in rating_colors {
                    check_apca(
                        p.on_accent,
                        c,
                        pick(ON_ACCENT),
                        &format!("strong {name}, {who}"),
                    );
                }
                let pill_colors = [
                    ("accent", p.accent),
                    ("success", p.success),
                    ("warning", p.warning),
                    ("danger", p.danger),
                    ("text_weak", p.text_weak),
                    ("alt", p.alt),
                ];
                let mut grounds = vec![("plain".to_owned(), style_of(&p).card)];
                for tint in &tints {
                    grounds.push(((*tint).to_owned(), card_colors(&p, dark, Some(tint)).0));
                }
                for (kind, bg) in grounds {
                    for (name, c) in rating_colors {
                        check_apca(
                            p.text,
                            blend(c, 24, bg),
                            pick(TEXT),
                            &format!("{kind} {name}, {who}"),
                        );
                    }
                    for (name, c) in pill_colors {
                        check_apca(
                            p.text,
                            blend(c, 40, bg),
                            pick(TEXT_WEAK),
                            &format!("{kind} pill {name}, {who}"),
                        );
                    }
                }
            }
        }
    }
}
