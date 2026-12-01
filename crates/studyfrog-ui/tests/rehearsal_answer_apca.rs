#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0217: rehearsal answer text meets EPIC-036 APCA contrast targets on both plain cards
//! (`style_of(&p).card`) and item-tinted cards (`item_look::card_colors`) across all 24 palettes,
//! including normal text (`p.text`), muted text (`p.text_weak`), links/accents (`p.accent`),
//! choice feedback (`p.success`, `p.danger`), and coloured Markdown/code spans (`hue_color`).

use eframe::egui::Color32;
use studyfrog_core::appearance::ACCENT_LIST;
use studyfrog_core::item_color::PALETTE;
use studyfrog_md::hue::HUES;
use studyfrog_ui::color_science::apca_abs;
use studyfrog_ui::item_look::card_colors;
use studyfrog_ui::theme::style::style_of;
use studyfrog_ui::theme::{Look, Palette, blend, palette_with};
use studyfrog_ui::theme_hue::hue_color;

const TEXT: (f32, f32) = (75.0, 90.0);
const TEXT_WEAK: (f32, f32) = (58.0, 75.0);
const ON_ACCENT: (f32, f32) = (60.0, 75.0);
const COLOURED_TEXT: (f32, f32) = (45.0, 60.0);
const HEX_TINTS: [&str; 11] = [
    "#4A90E2", "#D9534F", "#2E8B57", "#000000", "#FFFFFF", "#FFFF00", "#00FF00", "#FF00FF",
    "#00FFFF", "#FF0000", "#0000FF",
];

fn all_palettes() -> Vec<(String, bool, bool, Palette)> {
    let mut out = Vec::with_capacity(24);
    for dark in [true, false] {
        for high_contrast in [false, true] {
            for accent in ACCENT_LIST {
                let p = palette_with(
                    dark,
                    Look {
                        accent,
                        high_contrast,
                    },
                );
                out.push((
                    format!("dark {dark}, high_contrast {high_contrast}, {accent:?}"),
                    dark,
                    high_contrast,
                    p,
                ));
            }
        }
    }
    assert_eq!(out.len(), 24);
    out
}

fn check_apca(fg: Color32, bg: Color32, goal: f32, what: &str) {
    let lc = apca_abs(fg, bg);
    assert!(
        lc >= goal,
        "{what}: Lc {lc:.1} < {goal} for {fg:?} on {bg:?}"
    );
}

#[test]
fn plain_rehearsal_card_answer_text_meets_apca_targets() {
    for (who, dark, hc, p) in all_palettes() {
        let card = style_of(&p).card;
        let pick = |t: (f32, f32)| if hc { t.1 } else { t.0 };
        check_apca(p.text, card, pick(TEXT), &format!("answer text, {who}"));
        check_apca(
            p.text_weak,
            card,
            pick(TEXT_WEAK),
            &format!("weak answer text, {who}"),
        );
        for (name, c) in [
            ("accent", p.accent),
            ("success", p.success),
            ("warning", p.warning),
            ("danger", p.danger),
        ] {
            check_apca(
                c,
                card,
                pick(COLOURED_TEXT),
                &format!("answer {name}, {who}"),
            );
        }
        for hue in HUES {
            let c = hue_color(hue, dark, hc, &p);
            check_apca(
                c,
                card,
                if hc { 90.0 } else { 60.0 },
                &format!("answer span {hue:?}, {who}"),
            );
        }
    }
}

#[test]
fn tinted_rehearsal_card_answer_text_meets_apca_targets() {
    let tints: Vec<&str> = PALETTE
        .iter()
        .map(|(word, _, _)| *word)
        .chain(HEX_TINTS)
        .collect();
    for (who, dark, hc, p) in all_palettes() {
        let pick = |t: (f32, f32)| if hc { t.1 } else { t.0 };
        for tint in &tints {
            let (fill, _) = card_colors(&p, dark, Some(tint));
            check_apca(
                p.text,
                fill,
                pick(TEXT),
                &format!("tinted ({tint}) answer text, {who}"),
            );
            check_apca(
                p.text_weak,
                fill,
                pick(TEXT_WEAK),
                &format!("tinted ({tint}) weak answer text, {who}"),
            );
            for (name, c) in [
                ("accent", p.accent),
                ("success", p.success),
                ("warning", p.warning),
                ("danger", p.danger),
            ] {
                check_apca(
                    c,
                    fill,
                    pick(COLOURED_TEXT),
                    &format!("tinted ({tint}) answer {name}, {who}"),
                );
            }
            for hue in HUES {
                let c = hue_color(hue, dark, hc, &p);
                check_apca(
                    c,
                    fill,
                    if hc { 90.0 } else { 60.0 },
                    &format!("tinted ({tint}) answer span {hue:?}, {who}"),
                );
            }
        }
    }
}

#[test]
fn rating_buttons_and_pills_meet_apca_targets_on_plain_and_tinted_cards() {
    let tints: Vec<&str> = PALETTE
        .iter()
        .map(|(word, _, _)| *word)
        .chain(HEX_TINTS)
        .collect();
    for (who, dark, hc, p) in all_palettes() {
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
                &format!("strong rating button {name}, {who}"),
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
                    &format!("{kind} rating button {name}, {who}"),
                );
            }
            for (name, c) in pill_colors {
                check_apca(
                    p.text,
                    blend(c, 40, bg),
                    pick(TEXT_WEAK),
                    &format!("{kind} kit::pill {name}, {who}"),
                );
            }
        }
    }
}
