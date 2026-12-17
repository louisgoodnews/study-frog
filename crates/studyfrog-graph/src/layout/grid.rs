//! The spatial grid of a layout: binning nodes into cells and pushing apart the pairs in range.

use super::Layout;
use crate::params::Params;

/// The grid column or row of coordinate `v`, clamped inside the grid.
fn cell_coord(l: &Layout, v: f32) -> usize {
    (((v + l.extent) / l.cell_size) as usize).min(l.cells_per_side - 1)
}

/// Sort node indices into grid cells (counting sort into preallocated arrays).
pub(super) fn bin_nodes(l: &mut Layout) {
    l.cell_start.fill(0);
    for i in 0..l.x.len() {
        let c = (cell_coord(l, l.y[i]) * l.cells_per_side + cell_coord(l, l.x[i])) as u32;
        l.cell_of[i] = c;
        l.cell_start[c as usize + 1] += 1;
    }
    for c in 0..l.cells_per_side * l.cells_per_side {
        l.cell_start[c + 1] += l.cell_start[c];
    }
    // Fill each cell from its start, using cell_start itself as the running cursor, then shift back.
    for i in 0..l.x.len() {
        let c = l.cell_of[i] as usize;
        l.cell_items[l.cell_start[c] as usize] = i as u32;
        l.cell_start[c] += 1;
    }
    for c in (1..=l.cells_per_side * l.cells_per_side).rev() {
        l.cell_start[c] = l.cell_start[c - 1];
    }
    l.cell_start[0] = 0;
}

/// Push apart every pair closer than the cutoff, found through the grid (each pair once).
pub(super) fn repel(l: &mut Layout, p: &Params) {
    let cutoff2 = p.cutoff * p.cutoff;
    let side = l.cells_per_side;
    // Cells reach this far in each direction to cover every pair within the cutoff.
    let reach = ((p.cutoff / l.cell_size).ceil() as usize).min(side);
    for i in 0..l.x.len() {
        let (cx, cy) = (l.cell_of[i] as usize % side, l.cell_of[i] as usize / side);
        let (x0, x1) = (cx.saturating_sub(reach), (cx + reach).min(side - 1));
        for ny in cy.saturating_sub(reach)..=(cy + reach).min(side - 1) {
            // The cells of one row, x0 to x1, are adjacent in cell order, so their nodes are one run.
            let row = ny * side;
            for k in l.cell_start[row + x0]..l.cell_start[row + x1 + 1] {
                let j = l.cell_items[k as usize] as usize;
                if j > i {
                    push_pair(l, i, j, cutoff2, p.repulsion);
                }
            }
        }
    }
}

/// Push one pair of nodes apart by the smooth window force, when they are closer than the cutoff.
fn push_pair(l: &mut Layout, i: usize, j: usize, cutoff2: f32, strength: f32) {
    let (dx, dy) = (l.x[i] - l.x[j], l.y[i] - l.y[j]);
    let d2 = dx * dx + dy * dy;
    if d2 >= cutoff2 {
        return;
    }
    // The window (1 - d^2/cutoff^2)^2 takes the force smoothly to zero at the cutoff. A force that
    // jumps to zero there makes nodes near the boundary flicker in and out of range forever.
    let window = 1.0 - d2 / cutoff2;
    let scale = strength / (d2 + 1.0) * window * window;
    let (fx, fy) = (dx * scale, dy * scale);
    l.fx[i] += fx;
    l.fy[i] += fy;
    l.fx[j] -= fx;
    l.fy[j] -= fy;
}
