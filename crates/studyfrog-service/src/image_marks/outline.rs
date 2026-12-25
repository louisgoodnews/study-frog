//! Glyph outline flattening (`move_to`, `line_to`, `quad_to`, `curve_to`, `close`) into line segments. Pure.

use ttf_parser::OutlineBuilder;

use super::raster::Edge;

/// Collects flattened glyph outline edges mapped into pixel space.
pub(super) struct PathFlattener {
    pub edges: Vec<Edge>,
    pub start: (f32, f32),
    pub cur: (f32, f32),
    pub scale: f32,
    pub ox: f32,
    pub oy: f32,
}

impl OutlineBuilder for PathFlattener {
    fn move_to(&mut self, x: f32, y: f32) {
        let p = map_pt(self.ox, self.oy, self.scale, x, y);
        self.start = p;
        self.cur = p;
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let p = map_pt(self.ox, self.oy, self.scale, x, y);
        push_edge(&mut self.edges, self.cur, p);
        self.cur = p;
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        let p1 = map_pt(self.ox, self.oy, self.scale, x1, y1);
        let p2 = map_pt(self.ox, self.oy, self.scale, x, y);
        flatten_quad(&mut self.edges, self.cur, p1, p2, 0);
        self.cur = p2;
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        let p1 = map_pt(self.ox, self.oy, self.scale, x1, y1);
        let p2 = map_pt(self.ox, self.oy, self.scale, x2, y2);
        let p3 = map_pt(self.ox, self.oy, self.scale, x, y);
        flatten_curve(&mut self.edges, self.cur, p1, p2, p3, 0);
        self.cur = p3;
    }

    fn close(&mut self) {
        push_edge(&mut self.edges, self.cur, self.start);
        self.cur = self.start;
    }
}

/// Maps font-space `(x, y)` (Y-up) into pixel-space `(x, y)` (Y-down).
fn map_pt(ox: f32, oy: f32, scale: f32, x: f32, y: f32) -> (f32, f32) {
    (ox + x * scale, oy - y * scale)
}

/// Appends a non-degenerate edge.
fn push_edge(edges: &mut Vec<Edge>, a: (f32, f32), b: (f32, f32)) {
    if (a.0 - b.0).abs() > f32::EPSILON || (a.1 - b.1).abs() > f32::EPSILON {
        edges.push(Edge {
            x0: a.0,
            y0: a.1,
            x1: b.0,
            y1: b.1,
        });
    }
}

/// Recursively flattens a quadratic Bezier curve to within ~0.2 px.
fn flatten_quad(edges: &mut Vec<Edge>, p0: (f32, f32), p1: (f32, f32), p2: (f32, f32), depth: u8) {
    let mx = 0.25 * p0.0 + 0.5 * p1.0 + 0.25 * p2.0;
    let my = 0.25 * p0.1 + 0.5 * p1.1 + 0.25 * p2.1;
    let err = (mx - 0.5 * (p0.0 + p2.0)).hypot(my - 0.5 * (p0.1 + p2.1));
    if depth >= 7 || err <= 0.2 {
        push_edge(edges, p0, p2);
        return;
    }
    let q0 = (0.5 * (p0.0 + p1.0), 0.5 * (p0.1 + p1.1));
    let q1 = (0.5 * (p1.0 + p2.0), 0.5 * (p1.1 + p2.1));
    let m = (0.5 * (q0.0 + q1.0), 0.5 * (q0.1 + q1.1));
    flatten_quad(edges, p0, q0, m, depth + 1);
    flatten_quad(edges, m, q1, p2, depth + 1);
}

/// Recursively flattens a cubic Bezier curve to within ~0.2 px.
fn flatten_curve(
    edges: &mut Vec<Edge>,
    p0: (f32, f32),
    p1: (f32, f32),
    p2: (f32, f32),
    p3: (f32, f32),
    depth: u8,
) {
    let d1 = (p1.0 - (2.0 * p0.0 + p3.0) / 3.0).hypot(p1.1 - (2.0 * p0.1 + p3.1) / 3.0);
    let d2 = (p2.0 - (p0.0 + 2.0 * p3.0) / 3.0).hypot(p2.1 - (p0.1 + 2.0 * p3.1) / 3.0);
    if depth >= 7 || d1.max(d2) <= 0.25 {
        push_edge(edges, p0, p3);
        return;
    }
    let mid = |a: (f32, f32), b: (f32, f32)| (0.5 * (a.0 + b.0), 0.5 * (a.1 + b.1));
    let (a0, a1, a2) = (mid(p0, p1), mid(p1, p2), mid(p2, p3));
    let (b0, b1) = (mid(a0, a1), mid(a1, a2));
    let c = mid(b0, b1);
    flatten_curve(edges, p0, a0, b0, c, depth + 1);
    flatten_curve(edges, c, b1, a2, p3, depth + 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgba, RgbaImage};

    #[test]
    fn cubic_curve_to_flattens_and_fills_closed_shape() {
        let mut flat = PathFlattener {
            edges: Vec::new(),
            start: (0.0, 0.0),
            cur: (0.0, 0.0),
            scale: 1.0,
            ox: 0.0,
            oy: 40.0,
        };
        flat.move_to(5.0, 5.0);
        flat.curve_to(5.0, 35.0, 35.0, 35.0, 35.0, 5.0);
        flat.close();
        assert!(flat.edges.len() > 2);
        let mut img = RgbaImage::from_pixel(40, 40, Rgba([255, 255, 255, 255]));
        super::super::raster::fill_edges(&mut img, &flat.edges, Rgba([220, 38, 38, 255]));
        assert_eq!(img.get_pixel(20, 22).0, [220, 38, 38, 255]);
        assert_eq!(img.get_pixel(2, 2).0, [255, 255, 255, 255]);
    }
}
