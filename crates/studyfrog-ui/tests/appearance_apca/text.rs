use super::*;

/// The targets: (standard, high contrast).
pub(super) const TEXT: (f32, f32) = (75.0, 90.0);

pub(super) const TEXT_WEAK: (f32, f32) = (58.0, 75.0);

pub(super) const ON_ACCENT: (f32, f32) = (60.0, 75.0);

pub(super) const COLOURED_TEXT: (f32, f32) = (45.0, 60.0);

pub(super) const DIVIDER: (f32, f32) = (15.0, 50.0);

pub(super) const DIVIDER_MAX: f32 = 28.0;

/// Light text on a dark theme stops short of white on black (halation).
pub(super) const DARK_TEXT_MAX: f32 = 100.0;

pub(super) fn all() -> Vec<(String, bool, bool, Palette)> {
    with_accent()
        .into_iter()
        .map(|(w, d, h, _, p)| (w, d, h, p))
        .collect()
}

pub(super) fn with_accent() -> Vec<(String, bool, bool, Accent, Palette)> {
    let mut out = Vec::new();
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
                let who = format!("dark {dark}, high contrast {high_contrast}, {accent:?}");
                out.push((who, dark, high_contrast, accent, p));
            }
        }
    }
    assert_eq!(out.len(), 24);
    out
}

pub(super) fn at_least(text: Color32, bgs: &[Color32], goal: f32, what: &str) {
    for bg in bgs {
        let lc = apca_abs(text, *bg);
        assert!(
            lc >= goal,
            "{what}: Lc {lc:.1} < {goal} for {text:?} on {bg:?}"
        );
    }
}

#[test]
pub(super) fn text_and_secondary_text_meet_their_apca_targets() {
    for (who, dark, hc, p) in all() {
        let pick = |t: (f32, f32)| if hc { t.1 } else { t.0 };
        let grounds = [p.background, p.panel, p.surface];
        at_least(
            p.text,
            &[p.background, p.panel, p.surface, p.surface_hover],
            pick(TEXT),
            &format!("text, {who}"),
        );
        at_least(
            p.text_weak,
            &grounds,
            pick(TEXT_WEAK),
            &format!("weak text, {who}"),
        );
        assert!(
            apca_abs(p.text_weak, p.surface) < apca_abs(p.text, p.surface),
            "hierarchy, {who}"
        );
        if dark && !hc {
            assert!(
                apca_abs(p.text, p.background) <= DARK_TEXT_MAX,
                "halation, {who}"
            );
        }
    }
}

#[test]
pub(super) fn accents_status_colours_and_text_on_the_accent_meet_their_targets() {
    for (who, _, hc, p) in all() {
        let pick = |t: (f32, f32)| if hc { t.1 } else { t.0 };
        at_least(
            p.on_accent,
            &[p.accent],
            pick(ON_ACCENT),
            &format!("on accent, {who}"),
        );
        for c in [p.accent, p.success, p.warning, p.danger, p.alt] {
            at_least(
                c,
                &[p.background, p.panel, p.surface],
                pick(COLOURED_TEXT),
                &format!("coloured text, {who}"),
            );
        }
    }
}

#[test]
pub(super) fn dividers_are_quiet_but_visible() {
    for (who, _, hc, p) in all() {
        for bg in [p.panel, p.surface] {
            let lc = apca_abs(p.border, bg);
            if hc {
                assert!(lc >= DIVIDER.1, "border Lc {lc:.1}, {who}");
            } else {
                assert!(
                    (DIVIDER.0..=DIVIDER_MAX).contains(&lc),
                    "border Lc {lc:.1}, {who}"
                );
            }
        }
    }
}
