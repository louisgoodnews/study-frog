//! Anti-aliased non-zero winding scanline rasterization for flattened glyph edges. Pure.

use image::{Rgba, RgbaImage};

/// A flattened line segment in pixel coordinates.
#[derive(Debug, Clone, Copy)]
pub(super) struct Edge {
    pub x0: f32,
    pub y0: f32,
    pub x1: f32,
    pub y1: f32,
}

/// Fills closed contours in `edges` onto `img` using 4x vertical supersampled non-zero winding.
pub(super) fn fill_edges(img: &mut RgbaImage, edges: &[Edge], color: Rgba<u8>) {
    let Some((x0, x1, y0, y1)) = edge_bounds(edges, img.width(), img.height()) else {
        return;
    };
    let mut cov = vec![0.0_f32; (x1 - x0 + 1) as usize];
    let mut hits = Vec::new();
    for py in y0..=y1 {
        cov.fill(0.0);
        for sub in 0..4 {
            let sy = py as f32 + (sub as f32 + 0.5) * 0.25;
            accumulate_subscan(edges, sy, x0, x1, &mut cov, &mut hits);
        }
        for (i, &alpha) in cov.iter().enumerate() {
            if alpha > 0.0 {
                super::draw::blend_pixel(img, x0 + i as i32, py, color, alpha);
            }
        }
    }
}

/// Computes clipped integer pixel bounds of `edges`, or `None` if empty/outside.
fn edge_bounds(edges: &[Edge], w: u32, h: u32) -> Option<(i32, i32, i32, i32)> {
    let mut min_x = f32::INFINITY;
    let mut max_x = f32::NEG_INFINITY;
    let mut min_y = f32::INFINITY;
    let mut max_y = f32::NEG_INFINITY;
    for e in edges {
        min_x = min_x.min(e.x0).min(e.x1);
        max_x = max_x.max(e.x0).max(e.x1);
        min_y = min_y.min(e.y0).min(e.y1);
        max_y = max_y.max(e.y0).max(e.y1);
    }
    let (x0, x1) = (
        (min_x.floor() as i32).max(0),
        (max_x.ceil() as i32).min(w as i32 - 1),
    );
    let (y0, y1) = (
        (min_y.floor() as i32).max(0),
        (max_y.ceil() as i32).min(h as i32 - 1),
    );
    (x0 <= x1 && y0 <= y1).then_some((x0, x1, y0, y1))
}

/// Intersects `edges` with horizontal sub-scanline `sy` and adds `0.25 * coverage` into `cov`.
fn accumulate_subscan(
    edges: &[Edge],
    sy: f32,
    x0: i32,
    x1: i32,
    cov: &mut [f32],
    hits: &mut Vec<(f32, i32)>,
) {
    hits.clear();
    for e in edges {
        if e.y0 <= sy && sy < e.y1 {
            hits.push((e.x0 + (sy - e.y0) / (e.y1 - e.y0) * (e.x1 - e.x0), 1));
        } else if e.y1 <= sy && sy < e.y0 {
            hits.push((e.x1 + (sy - e.y1) / (e.y0 - e.y1) * (e.x0 - e.x1), -1));
        }
    }
    hits.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut winding = 0_i32;
    let mut span_start = 0.0_f32;
    for &(hx, dir) in hits.iter() {
        if winding != 0 && hx > span_start {
            let ps = (span_start.floor() as i32).max(x0);
            let pe = (hx.floor() as i32).min(x1);
            for px in ps..=pe {
                let overlap = (hx.min(px as f32 + 1.0) - span_start.max(px as f32)).max(0.0);
                cov[(px - x0) as usize] += 0.25 * overlap;
            }
        }
        span_start = hx;
        winding += dir;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nested_same_direction_contours_do_not_double_accumulate() {
        let mut cov = [0.0_f32; 10];
        let mut hits = Vec::new();
        let edges = [
            Edge {
                x0: 1.0,
                y0: 0.0,
                x1: 1.0,
                y1: 10.0,
            },
            Edge {
                x0: 3.0,
                y0: 0.0,
                x1: 3.0,
                y1: 10.0,
            },
            Edge {
                x0: 7.0,
                y0: 10.0,
                x1: 7.0,
                y1: 0.0,
            },
            Edge {
                x0: 9.0,
                y0: 10.0,
                x1: 9.0,
                y1: 0.0,
            },
        ];
        accumulate_subscan(&edges, 5.0, 0, 9, &mut cov, &mut hits);
        for (x, &c) in cov.iter().enumerate() {
            assert!(c <= 0.25 + 1e-6, "pixel {x} over-accumulated coverage {c}");
        }
        assert!((cov[5] - 0.25).abs() < 1e-6);
    }
}
