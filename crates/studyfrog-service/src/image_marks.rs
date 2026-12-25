//! Picture annotations: relative coordinates, mark shapes and text labels burned into RGBA pixels. Pure.

mod draw;
mod outline;
mod raster;
mod text;

use image::{DynamicImage, Rgba, RgbaImage};

use crate::session::ServiceError;

/// Maximum number of marks allowed in a single annotation request.
pub const MAX_MARKS: usize = 200;
/// Maximum character count allowed in a single text mark.
pub const MAX_TEXT_LEN: usize = 200;
/// High-contrast red stroke and text color (`#DC2626`) used for marks.
const MARK_COLOR: Rgba<u8> = Rgba([220, 38, 38, 255]);

/// A normalized coordinate in `0.0..=1.0` relative to the picture's width and height.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    /// Horizontal position (`0.0` is left, `1.0` is right).
    pub x: f32,
    /// Vertical position (`0.0` is top, `1.0` is bottom).
    pub y: f32,
}

/// One annotation mark drawn onto a picture.
#[derive(Debug, Clone, PartialEq)]
pub enum Mark {
    /// Axis-aligned rectangle outline between `from` and `to`.
    Box {
        /// One corner of the rectangle.
        from: Point,
        /// Opposite corner of the rectangle.
        to: Point,
    },
    /// Straight line from `from` to `to` with an arrowhead at `to`.
    Arrow {
        /// Tail of the arrow.
        from: Point,
        /// Tip of the arrow.
        to: Point,
    },
    /// Text label whose top-left corner starts at `at`.
    Text {
        /// Top-left anchor of the label.
        at: Point,
        /// Label text.
        text: String,
    },
}

/// Validates `marks` and draws them onto `image` in place.
pub fn draw_marks(image: &mut RgbaImage, marks: &[Mark]) -> Result<(), ServiceError> {
    if marks.len() > MAX_MARKS {
        return Err(ServiceError::Invalid(format!(
            "at most {MAX_MARKS} marks are allowed"
        )));
    }
    let validated: Vec<Mark> = marks.iter().map(validate_mark).collect::<Result<_, _>>()?;
    let (w, h) = image.dimensions();
    if w == 0 || h == 0 {
        return Ok(());
    }
    let stroke = (w / 400).max(2);
    for mark in &validated {
        match mark {
            Mark::Box { from, to } => {
                draw::draw_box(
                    image,
                    to_px(*from, w, h),
                    to_px(*to, w, h),
                    stroke,
                    MARK_COLOR,
                );
            }
            Mark::Arrow { from, to } => {
                draw::draw_arrow(
                    image,
                    to_px(*from, w, h),
                    to_px(*to, w, h),
                    stroke,
                    MARK_COLOR,
                );
            }
            Mark::Text { at, text } => {
                let (px, py) = to_px(*at, w, h);
                text::draw_text(image, px, py, text, MARK_COLOR);
            }
        }
    }
    Ok(())
}

/// Draws `marks` onto a `DynamicImage` and returns the annotated RGBA image.
pub fn render_marks(image: DynamicImage, marks: &[Mark]) -> Result<DynamicImage, ServiceError> {
    let mut rgba = image.to_rgba8();
    draw_marks(&mut rgba, marks)?;
    Ok(DynamicImage::ImageRgba8(rgba))
}

/// Validates a point, rejecting NaN or infinite coordinates and clamping to `0.0..=1.0`.
fn validate_point(p: Point) -> Result<Point, ServiceError> {
    if !p.x.is_finite() || !p.y.is_finite() {
        return Err(ServiceError::Invalid(
            "mark coordinates must be finite numbers".to_owned(),
        ));
    }
    Ok(Point {
        x: p.x.clamp(0.0, 1.0),
        y: p.y.clamp(0.0, 1.0),
    })
}

/// Validates and clamps a single mark.
fn validate_mark(mark: &Mark) -> Result<Mark, ServiceError> {
    match mark {
        Mark::Box { from, to } => Ok(Mark::Box {
            from: validate_point(*from)?,
            to: validate_point(*to)?,
        }),
        Mark::Arrow { from, to } => Ok(Mark::Arrow {
            from: validate_point(*from)?,
            to: validate_point(*to)?,
        }),
        Mark::Text { at, text } => {
            if text.chars().count() > MAX_TEXT_LEN {
                return Err(ServiceError::Invalid(format!(
                    "mark text must be at most {MAX_TEXT_LEN} characters"
                )));
            }
            Ok(Mark::Text {
                at: validate_point(*at)?,
                text: text.clone(),
            })
        }
    }
}

/// Converts a clamped relative `Point` into pixel coordinates `(x, y)` on a `w x h` image.
fn to_px(p: Point, w: u32, h: u32) -> (i32, i32) {
    let x = (p.x * w.saturating_sub(1) as f32).round() as i32;
    let y = (p.y * h.saturating_sub(1) as f32).round() as i32;
    (x, y)
}
