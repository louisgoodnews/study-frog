//! Rasterising one text line to the model's input: a square of SIDE by SIDE pixels, paper at 1.0 and ink at
//! -1.0 (the processor's normalisation of white and black). The line's bounding box is stretched to fill the
//! square inside a margin, as the TrOCR image processor resizes. Pure; no tensor types.

use studyfrog_config::pdf_recognise::InputLine;

/// Side of the square, in pixels (TrOCR's input size).
pub const SIDE: usize = 384;
/// Empty border around the line, in pixels.
const MARGIN: f32 = 16.0;
/// Pen radius in pixels. A placeholder: not measured against the samples (STORY-0267, open).
const PEN_RADIUS: f32 = 2.0;
/// Step along a segment, in pixels, so that fast strokes leave no gaps.
const STEP: f32 = 0.5;
/// Value of a blank pixel after normalisation.
const PAPER: f32 = 1.0;
/// Value of an ink pixel after normalisation.
const INK: f32 = -1.0;

/// Maps page points to pixels: the origin of the bounding box and the scale per axis.
struct Frame {
    min_x: f32,
    min_y: f32,
    scale_x: f32,
    scale_y: f32,
}

/// The frame of a line's bounding box, or `None` when the line has no points.
fn frame(line: &InputLine) -> Option<Frame> {
    let points: Vec<(f32, f32)> = line
        .strokes
        .iter()
        .flat_map(|s| s.points.iter().map(|p| (p.x, p.y)))
        .collect();
    let min_x = points.iter().map(|p| p.0).fold(f32::INFINITY, f32::min);
    let max_x = points.iter().map(|p| p.0).fold(f32::NEG_INFINITY, f32::max);
    let min_y = points.iter().map(|p| p.1).fold(f32::INFINITY, f32::min);
    let max_y = points.iter().map(|p| p.1).fold(f32::NEG_INFINITY, f32::max);
    if min_x > max_x {
        return None;
    }
    let inner = SIDE as f32 - 2.0 * MARGIN;
    Some(Frame {
        min_x,
        min_y,
        scale_x: inner / (max_x - min_x).max(1.0),
        scale_y: inner / (max_y - min_y).max(1.0),
    })
}

/// The pixel of a page point under the frame.
fn to_pixel(frame: &Frame, x: f32, y: f32) -> (f32, f32) {
    (
        (x - frame.min_x) * frame.scale_x + MARGIN,
        (y - frame.min_y) * frame.scale_y + MARGIN,
    )
}

/// The square for one line, row by row, one value per pixel. Blank when the line has no points.
pub fn rasterise(line: &InputLine) -> Vec<f32> {
    let mut image = vec![PAPER; SIDE * SIDE];
    let Some(frame) = frame(line) else {
        return image;
    };
    for stroke in &line.strokes {
        let pixels: Vec<(f32, f32)> = stroke
            .points
            .iter()
            .map(|p| to_pixel(&frame, p.x, p.y))
            .collect();
        if let [only] = pixels.as_slice() {
            stamp(&mut image, *only);
        }
        for pair in pixels.windows(2) {
            draw_segment(&mut image, pair[0], pair[1]);
        }
    }
    image
}

/// Paint the pen along the segment from `a` to `b`.
fn draw_segment(image: &mut [f32], a: (f32, f32), b: (f32, f32)) {
    let length = (b.0 - a.0).hypot(b.1 - a.1);
    let steps = (length / STEP).ceil().max(1.0) as usize;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        stamp(image, (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t));
    }
}

/// Paint one disc of ink centred on `(x, y)`.
fn stamp(image: &mut [f32], (x, y): (f32, f32)) {
    let (y0, y1) = span(y);
    for row in y0..=y1 {
        paint_row(image, row, span(x), (x, y));
    }
}

/// Paint the ink pixels of one row that lie inside the pen's disc.
fn paint_row(image: &mut [f32], row: usize, (x0, x1): (usize, usize), (x, y): (f32, f32)) {
    for col in x0..=x1 {
        let (dx, dy) = (col as f32 - x, row as f32 - y);
        if dx * dx + dy * dy <= PEN_RADIUS * PEN_RADIUS {
            image[row * SIDE + col] = INK;
        }
    }
}

/// The inclusive pixel range a pen at `v` can touch along one axis, clamped to the square.
fn span(v: f32) -> (usize, usize) {
    let last = (SIDE - 1) as f32;
    let lo = (v - PEN_RADIUS).floor().clamp(0.0, last) as usize;
    let hi = (v + PEN_RADIUS).ceil().clamp(0.0, last) as usize;
    (lo, hi)
}
