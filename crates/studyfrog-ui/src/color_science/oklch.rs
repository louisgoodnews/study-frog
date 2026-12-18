use super::*;

/// A colour in OKLCH: perceptual lightness `l` (0 black to 1 white), chroma `c` (0 grey, about 0.37 at most
/// in sRGB) and hue angle `h` in degrees.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Oklch {
    /// Lightness, 0 to 1.
    pub l: f32,
    /// Chroma, 0 and up.
    pub c: f32,
    /// Hue, degrees.
    pub h: f32,
}

/// A colour in OKLCH (a shorter way to write [`Oklch`]).
pub const fn lch(l: f32, c: f32, h: f32) -> Oklch {
    Oklch { l, c, h }
}

/// An sRGB channel (0 to 255) as linear light (0 to 1), by the sRGB transfer function.
pub fn to_linear(v: u8) -> f64 {
    let v = f64::from(v) / 255.0;
    if v <= 0.040_45 {
        v / 12.92
    } else {
        ((v + 0.055) / 1.055).powf(2.4)
    }
}

/// Converts a linear light channel to an sRGB byte, clamping it to the range from zero to one.
pub(in super::super) fn from_linear(v: f64) -> u8 {
    let v = v.clamp(0.0, 1.0);
    let s = if v <= 0.003_130_8 {
        v * 12.92
    } else {
        1.055 * v.powf(1.0 / 2.4) - 0.055
    };
    (s * 255.0).round() as u8
}

/// Linear sRGB to Oklab `[L, a, b]`.
pub fn linear_to_oklab([r, g, b]: [f64; 3]) -> [f64; 3] {
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * g + 0.051_445_992_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * g + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * g + 0.629_978_700_5 * b).cbrt();
    [
        0.210_454_255_3 * l + 0.793_617_785_0 * m - 0.004_072_046_8 * s,
        1.977_998_495_1 * l - 2.428_592_205_0 * m + 0.450_593_709_9 * s,
        0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766_0 * s,
    ]
}

/// Oklab `[L, a, b]` to linear sRGB (may fall outside 0 to 1 when the colour is outside sRGB).
pub fn oklab_to_linear([ll, a, b]: [f64; 3]) -> [f64; 3] {
    let l = (ll + 0.396_337_777_4 * a + 0.215_803_757_3 * b).powi(3);
    let m = (ll - 0.105_561_345_8 * a - 0.063_854_172_8 * b).powi(3);
    let s = (ll - 0.089_484_177_5 * a - 1.291_485_548_0 * b).powi(3);
    [
        4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s,
        -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s,
        -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701_0 * s,
    ]
}

/// The Oklab coordinates of an sRGB colour.
pub fn rgb_to_oklab(c: Color32) -> [f64; 3] {
    linear_to_oklab([to_linear(c.r()), to_linear(c.g()), to_linear(c.b())])
}

/// The OKLCH coordinates of an sRGB colour (`h` is 0 for greys).
pub fn rgb_to_oklch(c: Color32) -> Oklch {
    let [l, a, b] = rgb_to_oklab(c);
    let chroma = a.hypot(b);
    let hue = if chroma < 1e-6 {
        0.0
    } else {
        b.atan2(a).to_degrees().rem_euclid(360.0)
    };
    lch(l as f32, chroma as f32, hue as f32)
}

/// Converts an OKLCH colour with the given chroma to its Lab components.
pub(in super::super) fn lab_of(o: Oklch, c: f64) -> [f64; 3] {
    let h = f64::from(o.h).to_radians();
    [f64::from(o.l), c * h.cos(), c * h.sin()]
}

/// Returns whether every RGB channel lies within the displayable range.
pub(in super::super) fn fits(rgb: [f64; 3]) -> bool {
    rgb.iter().all(|v| (-1e-4..=1.0 + 1e-4).contains(v))
}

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
