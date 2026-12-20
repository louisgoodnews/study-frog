//! The memory budget of inline pictures (DEC-0102): every limit in one place, and the size rule that
//! follows from them. Pure.

/// The longest side, in texels, a picture is decoded to; a larger picture is scaled down to fit.
pub const MAX_SIDE_TEXELS: u32 = 1600;
/// The most pixels a picture may declare in its header; a larger picture is refused before it is decoded.
pub const MAX_SOURCE_PIXELS: u64 = 24_000_000;
/// The bytes of one texel of an uploaded texture (RGBA, 8 bits a channel).
pub const BYTES_PER_TEXEL: usize = 4;
/// The bytes of the largest picture the size rule can produce: 1600 x 1600 texels.
pub const MAX_PICTURE_BYTES: usize =
    MAX_SIDE_TEXELS as usize * MAX_SIDE_TEXELS as usize * BYTES_PER_TEXEL;
/// The most texture bytes the pictures of one card may take; a picture past it shows its placeholder.
pub const CARD_BUDGET_BYTES: usize = 32 * 1024 * 1024;
/// The most texture bytes the picture cache holds; the least recently used picture is dropped first.
pub const CACHE_BUDGET_BYTES: usize = 64 * 1024 * 1024;

/// Whether a picture of `width` x `height` pixels, as its header declares them, is too large to decode.
pub fn refused(width: u32, height: u32) -> bool {
    u64::from(width) * u64::from(height) > MAX_SOURCE_PIXELS
}

/// The size a picture of `width` x `height` is decoded to: the same size when both sides fit in
/// [`MAX_SIDE_TEXELS`], otherwise scaled down with its aspect ratio so the longer side fits. Never larger.
pub fn fit_size(width: u32, height: u32) -> (u32, u32) {
    let longest = width.max(height);
    if longest <= MAX_SIDE_TEXELS || longest == 0 {
        return (width, height);
    }
    let scale = |side: u32| {
        let scaled = u64::from(side) * u64::from(MAX_SIDE_TEXELS) / u64::from(longest);
        u32::try_from(scaled.max(1)).unwrap_or(MAX_SIDE_TEXELS)
    };
    (scale(width), scale(height))
}

/// The texture bytes of a picture of `width` x `height` texels.
pub fn texture_bytes(width: usize, height: usize) -> usize {
    width * height * BYTES_PER_TEXEL
}

#[cfg(test)]
mod tests;
