use super::*;

/// Whether the OKLCH colour can be shown in sRGB as it is.
pub fn in_gamut(o: Oklch) -> bool {
    fits(oklab_to_linear(lab_of(o, f64::from(o.c))))
}

/// The largest chroma up to `limit` that sRGB can show at this lightness and hue. The gamut's slice is not convex
/// near its corners, so it steps down from `limit` until the colour fits, then bisects the last step (to 1e-5).
pub fn fit_chroma(l: f32, h: f32, limit: f32) -> f32 {
    const STEP: f32 = 0.005;
    let fits = |c: f32| in_gamut(lch(l, c, h));
    let mut hi = limit.max(0.0);
    if fits(hi) {
        return hi;
    }
    let mut lo = (hi - STEP).max(0.0);
    while lo > 0.0 && !fits(lo) {
        hi = lo;
        lo = (lo - STEP).max(0.0);
    }
    while hi - lo > 1e-5 {
        let mid = (lo + hi) / 2.0;
        if fits(mid) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    lo
}

/// The largest chroma sRGB can show at this lightness and hue.
pub fn max_chroma(l: f32, h: f32) -> f32 {
    fit_chroma(l, h, 0.4)
}

/// An OKLCH colour in sRGB. A colour outside sRGB keeps its lightness and hue and loses chroma until it fits
/// (the gamut mapping CSS Color 4 describes, without its just-noticeable-difference shortcut).
pub fn oklch_to_rgb(o: Oklch) -> Color32 {
    let c = f64::from(fit_chroma(o.l, o.h, o.c));
    let [r, g, b] = oklab_to_linear(lab_of(o, c));
    Color32::from_rgb(from_linear(r), from_linear(g), from_linear(b))
}

/// `a` and `b` mixed in Oklab (`share` of `b`, 0 to 1), so a tint changes lightness evenly whatever its hue.
pub fn mix_oklab(a: Color32, b: Color32, share: f32) -> Color32 {
    let (x, y, t) = (
        rgb_to_oklab(a),
        rgb_to_oklab(b),
        f64::from(share.clamp(0.0, 1.0)),
    );
    let m = [0, 1, 2].map(|i| x[i] + (y[i] - x[i]) * t);
    let [r, g, b] = oklab_to_linear(m);
    Color32::from_rgb(from_linear(r), from_linear(g), from_linear(b))
}

/// APCA's screen luminance of a colour: a plain 2.4 power per channel, as APCA-W3 defines it.
pub fn apca_y(c: Color32) -> f64 {
    let ch = |v: u8| (f64::from(v) / 255.0).powf(2.4);
    0.212_672_9 * ch(c.r()) + 0.715_152_2 * ch(c.g()) + 0.072_175 * ch(c.b())
}

/// Lifts a luminance below the black threshold so that dark colours keep a smooth curve.
pub(in crate::color_science) fn soft_clamp(y: f64) -> f64 {
    const BLACK_THRESHOLD: f64 = 0.022;
    if y < BLACK_THRESHOLD {
        y + (BLACK_THRESHOLD - y).powf(1.414)
    } else {
        y
    }
}

/// The APCA lightness contrast `Lc` of `text` on `bg`: positive for dark text on a light background, negative
/// for light text on a dark one, about -108 to 106; 0 when the contrast is too low to count (|Lc| under 10).
/// Read its size: 90 is preferred for body text, 75 the least for body text, 60 for other content text, 45 for
/// large text and icons, 15 the least for a divider that should be seen.
pub fn apca_lc(text: Color32, bg: Color32) -> f32 {
    let (yt, yb) = (soft_clamp(apca_y(text)), soft_clamp(apca_y(bg)));
    if (yb - yt).abs() < 0.0005 {
        return 0.0;
    }
    let out = if yb > yt {
        let s = (yb.powf(0.56) - yt.powf(0.57)) * 1.14;
        if s < 0.1 { 0.0 } else { s - 0.027 }
    } else {
        let s = (yb.powf(0.65) - yt.powf(0.62)) * 1.14;
        if s > -0.1 { 0.0 } else { s + 0.027 }
    };
    (out * 100.0) as f32
}

/// The size of the APCA contrast, whatever the polarity.
pub fn apca_abs(text: Color32, bg: Color32) -> f32 {
    apca_lc(text, bg).abs()
}
