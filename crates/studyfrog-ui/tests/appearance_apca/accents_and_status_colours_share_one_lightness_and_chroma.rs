use super::*;

#[test]
pub(super) fn accents_and_status_colours_share_one_lightness_and_chroma() {
    for (who, dark, hc, accent, p) in with_accent() {
        let t = tokens(dark, hc);
        let pairs = [
            (p.accent, accent_hue(accent)),
            (p.success, SUCCESS_HUE),
            (p.warning, WARNING_HUE),
            (p.danger, DANGER_HUE),
            (p.alt, ALT_HUE),
        ];
        for (c, hue) in pairs {
            let o = rgb_to_oklch(c);
            assert!(
                (o.l - t.accent_l).abs() < 0.006,
                "L {} of {c:?}, {who}",
                o.l
            );
            let want = t.accent_c.min(max_chroma(t.accent_l, hue));
            assert!(
                (o.c - want).abs() < 0.012,
                "C {} not {want} for {c:?}, {who}",
                o.c
            );
        }
    }
}

#[test]
pub(super) fn surfaces_climb_in_equal_lightness_steps() {
    for (who, _, _, p) in all() {
        let l = |c| rgb_to_oklch(c).l;
        let (a, b, c) = (l(p.background), l(p.panel), l(p.surface));
        let step = b - a;
        assert!(step > 0.015, "background to panel {step}, {who}");
        assert!(
            ((c - b) - step).abs() < 0.004,
            "panel to surface {} vs {step}, {who}",
            c - b
        );
        assert!(
            (l(p.surface_hover) - c).abs() >= step - 0.004,
            "hover, {who}"
        );
    }
}

#[test]
pub(super) fn note_colours_and_item_tints_stay_readable() {
    for (who, dark, hc, p) in all() {
        for hue in HUES {
            let c = hue_color(hue, dark, hc, &p);
            at_least(
                c,
                &[p.panel, p.surface],
                if hc { 90.0 } else { 60.0 },
                &format!("{hue:?}, {who}"),
            );
        }
        for (word, _, _) in PALETTE {
            let (fill, _) = card_colors(&p, dark, Some(word));
            at_least(
                p.text,
                &[fill],
                if hc { 90.0 } else { 75.0 },
                &format!("text on {word}, {who}"),
            );
            at_least(
                p.text_weak,
                &[fill],
                58.0_f32.min(apca_abs(p.text_weak, p.surface)),
                &format!("weak on {word}, {who}"),
            );
        }
    }
}
