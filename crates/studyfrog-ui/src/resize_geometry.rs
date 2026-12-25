//! Resize dialog geometry and dimension validation (EPIC-094 slice 3). Pure: no display.

use studyfrog_service::image_edit::{MAX_PIXELS, Resample};

/// Active state of the picture resize overlay.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResizeEdit {
    /// Vault-relative path of the picture being resized.
    pub path: String,
    /// Original pixel dimensions `[width, height]` when known from the loaded texture.
    pub source_size: Option<[u32; 2]>,
    /// Current text in the width input.
    pub width: String,
    /// Current text in the height input.
    pub height: String,
    /// Whether to fit inside `(width, height)` while preserving source proportions.
    pub keep_aspect: bool,
    /// Resampling filter used for resizing.
    pub filter: Resample,
}

/// Creates a new resize state for `path`, prefilling `source_size` when known.
pub fn new_resize(path: String, source_size: Option<[u32; 2]>) -> ResizeEdit {
    let (width, height) = match source_size {
        Some([w, h]) => (w.to_string(), h.to_string()),
        None => (String::new(), String::new()),
    };
    ResizeEdit {
        path,
        source_size,
        width,
        height,
        keep_aspect: true,
        filter: Resample::Lanczos3,
    }
}

/// Parses and validates positive target dimensions against [`MAX_PIXELS`].
pub fn parsed_dimensions(edit: &ResizeEdit) -> Option<(u32, u32)> {
    let w = edit.width.trim().parse::<u32>().ok()?;
    let h = edit.height.trim().parse::<u32>().ok()?;
    if w == 0 || h == 0 || u64::from(w) * u64::from(h) > MAX_PIXELS {
        return None;
    }
    Some((w, h))
}

/// Computes the resulting preview pixel dimensions after applying `keep_aspect` and [`MAX_PIXELS`].
pub fn preview_dimensions(edit: &ResizeEdit) -> Option<(u32, u32)> {
    let (w, h) = parsed_dimensions(edit)?;
    if !edit.keep_aspect {
        return Some((w, h));
    }
    let Some([sw, sh]) = edit.source_size else {
        return Some((w, h));
    };
    Some(fit_aspect(sw.max(1), sh.max(1), w, h))
}

/// Fits source dimensions `(sw, sh)` inside `(max_w, max_h)` preserving aspect ratio, clamped to `1x1`.
pub fn fit_aspect(sw: u32, sh: u32, max_w: u32, max_h: u32) -> (u32, u32) {
    let (sw, sh, mw, mh) = (
        u64::from(sw),
        u64::from(sh),
        u64::from(max_w),
        u64::from(max_h),
    );
    if sw * mh >= sh * mw {
        let h = ((sh * mw + sw / 2) / sw).clamp(1, mh) as u32;
        (max_w, h)
    } else {
        let w = ((sw * mh + sh / 2) / sh).clamp(1, mw) as u32;
        (w, max_h)
    }
}
