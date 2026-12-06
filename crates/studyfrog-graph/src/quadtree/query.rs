//! Range and point queries over a quadtree.

use super::{Quadtree, Rect, SpatialItem, rect_contains_point, rect_intersects};

/// Queries all spatial items whose bounding rectangles intersect `range`.
///
/// Appends references to matching items into `results` without allocating tree nodes.
pub fn query_range<'a, T>(
    tree: &'a Quadtree<T>,
    range: &Rect,
    results: &mut Vec<&'a SpatialItem<T>>,
) {
    if !rect_intersects(&tree.bounds, range) {
        return;
    }

    for item in &tree.items {
        if rect_intersects(&item.rect, range) {
            results.push(item);
        }
    }

    if let Some(children) = &tree.children {
        for child in children.iter() {
            query_range(child, range, results);
        }
    }
}

/// Queries all spatial items whose bounding rectangles contain the 2D point `(px, py)`.
///
/// Appends references to matching items into `results` without allocating tree nodes.
pub fn query_point<'a, T>(
    tree: &'a Quadtree<T>,
    px: f64,
    py: f64,
    results: &mut Vec<&'a SpatialItem<T>>,
) {
    if !rect_contains_point(&tree.bounds, px, py) {
        return;
    }

    for item in &tree.items {
        if rect_contains_point(&item.rect, px, py) {
            results.push(item);
        }
    }

    if let Some(children) = &tree.children {
        for child in children.iter() {
            query_point(child, px, py, results);
        }
    }
}
