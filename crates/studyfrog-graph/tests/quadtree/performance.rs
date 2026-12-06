//! Viewport culling on a thousand items: the quadtree answers like a brute-force scan, and fast.

use std::time::Instant;

use studyfrog_graph::quadtree::{
    count, insert, new_quadtree, new_rect, new_spatial_item, query_range, rect_intersects,
};

#[test]
fn performance_1000_items_sub_millisecond_viewport_cull() {
    let bounds = new_rect(0.0, 0.0, 10_000.0, 10_000.0);
    let mut tree = new_quadtree::<usize>(bounds, 8, 6);

    let mut linear_items = Vec::with_capacity(1200);
    for i in 0..1200 {
        let x = (i * 37 % 9900) as f64;
        let y = (i * 73 % 9900) as f64;
        let item = new_spatial_item(format!("node-{i}"), new_rect(x, y, 50.0, 50.0), i);
        linear_items.push(item.clone());
        assert!(insert(&mut tree, item));
    }

    assert_eq!(count(&tree), 1200);

    // Viewport rectangle representing 1080p screen in canvas space
    let viewport = new_rect(2000.0, 2000.0, 1920.0, 1080.0);

    // Brute force ground truth
    let mut ground_truth: Vec<_> = linear_items
        .iter()
        .filter(|it| rect_intersects(&it.rect, &viewport))
        .map(|it| it.id.as_str())
        .collect();
    ground_truth.sort();

    // Quadtree query timing
    let mut hits = Vec::with_capacity(64);
    let start = Instant::now();
    for _ in 0..50 {
        hits.clear();
        query_range(&tree, &viewport, &mut hits);
    }
    let elapsed = start.elapsed();
    let per_query_us = (elapsed.as_micros() as f64) / 50.0;

    let mut hit_ids: Vec<_> = hits.iter().map(|it| it.id.as_str()).collect();
    hit_ids.sort();

    // Sub-millisecond requirement: per-query must be well under 1000 us (1 ms)
    assert_eq!(hit_ids, ground_truth);
    assert!(
        per_query_us < 500.0,
        "Expected <500us, got {per_query_us}us"
    );
}
