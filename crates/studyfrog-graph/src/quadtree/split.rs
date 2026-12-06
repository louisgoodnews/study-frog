//! Subdividing a full leaf into its four quadrants.

use super::{Quadtree, Rect, insert, new_quadtree, rect_contains_rect};

/// Subdivides a leaf node into 4 quadrant children [NW, NE, SW, SE] and pushes down items.
pub(super) fn subdivide<T>(tree: &mut Quadtree<T>) {
    let hw = tree.bounds.w / 2.0;
    let hh = tree.bounds.h / 2.0;
    let x = tree.bounds.x;
    let y = tree.bounds.y;
    let next_depth = tree.max_depth.saturating_sub(1);

    let mut children = Box::new([
        new_quadtree(Rect { x, y, w: hw, h: hh }, tree.capacity, next_depth),
        new_quadtree(
            Rect {
                x: x + hw,
                y,
                w: hw,
                h: hh,
            },
            tree.capacity,
            next_depth,
        ),
        new_quadtree(
            Rect {
                x,
                y: y + hh,
                w: hw,
                h: hh,
            },
            tree.capacity,
            next_depth,
        ),
        new_quadtree(
            Rect {
                x: x + hw,
                y: y + hh,
                w: hw,
                h: hh,
            },
            tree.capacity,
            next_depth,
        ),
    ]);

    let old_items = std::mem::take(&mut tree.items);
    for it in old_items {
        if let Some(child) = children
            .iter_mut()
            .find(|c| rect_contains_rect(&c.bounds, &it.rect))
        {
            insert(child, it);
        } else {
            tree.items.push(it);
        }
    }
    tree.children = Some(children);
}
