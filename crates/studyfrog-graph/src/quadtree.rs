//! 2D spatial quadtree indexing and viewport culling.
//!
//! Plain data representations of spatial rectangles, items, and quadtrees.
//! Adheres strictly to Principle P1: zero inherent impl blocks, all domain logic
//! lives in pure free functions.

mod query;
mod rect;
mod split;

pub use query::{query_point, query_range};
pub use rect::{new_rect, rect_contains_point, rect_contains_rect, rect_intersects};
use split::subdivide;

/// Axis-aligned 2D rectangle in top-left coordinates.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    /// X coordinate of the top-left corner.
    pub x: f64,
    /// Y coordinate of the top-left corner.
    pub y: f64,
    /// Width of the rectangle (must be non-negative).
    pub w: f64,
    /// Height of the rectangle (must be non-negative).
    pub h: f64,
}

/// A spatial item storing an identifier, bounding rectangle, and arbitrary payload.
#[derive(Debug, Clone, PartialEq)]
pub struct SpatialItem<T> {
    /// Unique item identifier.
    pub id: String,
    /// Bounding rectangle in spatial coordinates.
    pub rect: Rect,
    /// User payload attached to this spatial item.
    pub payload: T,
}

/// A 2D spatial quadtree index for fast range queries and viewport culling.
#[derive(Debug, Clone, PartialEq)]
pub struct Quadtree<T> {
    /// Bounding rectangle of this quadtree node.
    pub bounds: Rect,
    /// Maximum number of items in a leaf before subdividing.
    pub capacity: usize,
    /// Maximum remaining tree depth for recursive subdivision.
    pub max_depth: usize,
    /// Items contained directly within this node.
    pub items: Vec<SpatialItem<T>>,
    /// Child quadrants [NW, NE, SW, SE], or None if leaf.
    pub children: Option<Box<[Quadtree<T>; 4]>>,
}

/// Creates a new spatial item.
pub fn new_spatial_item<T>(id: impl Into<String>, rect: Rect, payload: T) -> SpatialItem<T> {
    SpatialItem {
        id: id.into(),
        rect,
        payload,
    }
}

/// Creates an empty quadtree covering `bounds` with the given capacity and max depth.
pub fn new_quadtree<T>(bounds: Rect, capacity: usize, max_depth: usize) -> Quadtree<T> {
    Quadtree {
        bounds,
        capacity,
        max_depth,
        items: Vec::new(),
        children: None,
    }
}

/// Inserts a spatial item into the quadtree.
///
/// Returns `true` if the item was successfully inserted, or `false` if it falls outside
/// the quadtree bounds or has invalid dimensions.
pub fn insert<T>(tree: &mut Quadtree<T>, item: SpatialItem<T>) -> bool {
    if !rect_contains_rect(&tree.bounds, &item.rect) {
        return false;
    }

    if let Some(children) = &mut tree.children {
        if let Some(child) = children
            .iter_mut()
            .find(|c| rect_contains_rect(&c.bounds, &item.rect))
        {
            return insert(child, item);
        }
        tree.items.push(item);
        return true;
    }

    tree.items.push(item);

    if tree.items.len() > tree.capacity && tree.max_depth > 0 {
        subdivide(tree);
    }

    true
}

/// Clears all items and collapses all child quadrants, leaving the tree empty.
pub fn clear<T>(tree: &mut Quadtree<T>) {
    tree.items.clear();
    tree.children = None;
}

/// Returns the total number of items stored in this node and all descendant quadrants.
pub fn count<T>(tree: &Quadtree<T>) -> usize {
    let mut total = tree.items.len();
    if let Some(children) = &tree.children {
        for child in children.iter() {
            total += count(child);
        }
    }
    total
}
