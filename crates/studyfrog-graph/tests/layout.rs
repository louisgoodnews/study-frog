#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Correctness of the layout: the grid against a brute-force oracle, convergence, bounds.

#[path = "layout/golden.rs"]
mod golden;
#[path = "layout/projection.rs"]
mod projection;
#[path = "layout/properties.rs"]
mod properties;

use studyfrog_graph::layout::{Layout, layout_new, layout_step};
use studyfrog_graph::params::{Params, params_default};

fn run(n: usize, edges: &[(u32, u32)], steps: usize, seed: u64, p: &Params) -> Layout {
    let mut l = layout_new(n, seed, p);
    for _ in 0..steps {
        layout_step(&mut l, edges, p);
    }
    l
}

fn dist(l: &Layout, a: usize, b: usize) -> f32 {
    ((l.x[a] - l.x[b]).powi(2) + (l.y[a] - l.y[b]).powi(2)).sqrt()
}

#[test]
fn equal_seeds_give_equal_layouts_and_different_seeds_do_not() {
    let p = params_default();
    let edges: Vec<_> = (0..30).map(|i| (i, (i + 1) % 30)).collect();
    assert_eq!(run(30, &edges, 40, 7, &p), run(30, &edges, 40, 7, &p));
    assert_ne!(run(30, &edges, 40, 7, &p).x, run(30, &edges, 40, 8, &p).x);
}

#[test]
fn the_grid_finds_exactly_the_repulsion_a_brute_force_pass_finds() {
    let p = Params {
        spring: 0.0,
        gravity: 0.0,
        damping: 1.0,
        max_step: 1e9,
        ..params_default()
    };
    let mut l = layout_new(120, 3, &p);
    // Spread nodes over several cells so both near and far pairs exist.
    for i in 0..120 {
        let t = i as f32;
        l.x[i] = ((t * 37.0) % 400.0) - 200.0;
        l.y[i] = ((t * 91.0) % 400.0) - 200.0;
    }
    let (px, py) = (l.x.clone(), l.y.clone());
    layout_step(&mut l, &[], &p);
    for i in 0..120 {
        let (mut fx, mut fy) = (0.0_f32, 0.0_f32);
        for j in (0..120).filter(|j| *j != i) {
            let (dx, dy) = (px[i] - px[j], py[i] - py[j]);
            let d2 = dx * dx + dy * dy;
            if d2 < p.cutoff * p.cutoff {
                let w = 1.0 - d2 / (p.cutoff * p.cutoff);
                let scale = p.repulsion / (d2 + 1.0) * w * w;
                fx += dx * scale;
                fy += dy * scale;
            }
        }
        // Starting from rest with damping 1, the velocity is exactly the force.
        assert!(
            (l.vx[i] - fx).abs() <= 1e-3 * (1.0 + fx.abs()),
            "node {i}: {} vs {fx}",
            l.vx[i]
        );
        assert!(
            (l.vy[i] - fy).abs() <= 1e-3 * (1.0 + fy.abs()),
            "node {i}: {} vs {fy}",
            l.vy[i]
        );
    }
}

#[test]
fn springs_settle_an_edge_near_its_rest_length() {
    let p = Params {
        repulsion: 0.0,
        gravity: 0.0,
        ..params_default()
    };
    let l = run(2, &[(0, 1)], 600, 1, &p);
    assert!(
        (dist(&l, 0, 1) - p.rest_length).abs() < 1.0,
        "{}",
        dist(&l, 0, 1)
    );
}

#[test]
fn connected_groups_end_up_closer_than_unconnected_ones() {
    let p = params_default();
    let tri = |o: u32| [(o, o + 1), (o + 1, o + 2), (o + 2, o)];
    let edges: Vec<_> = tri(0).into_iter().chain(tri(3)).collect();
    let l = run(6, &edges, 800, 5, &p);
    let within = (dist(&l, 0, 1) + dist(&l, 1, 2) + dist(&l, 3, 4) + dist(&l, 4, 5)) / 4.0;
    let between = (dist(&l, 0, 3) + dist(&l, 1, 4) + dist(&l, 2, 5)) / 3.0;
    assert!(within < between, "within {within} between {between}");
}

#[test]
fn every_kind_of_graph_comes_to_rest() {
    let p = params_default();
    let ring: Vec<_> = (0..100).map(|i| (i, (i + 1) % 100)).collect();
    let star: Vec<_> = (1..40).map(|i| (0, i)).collect();
    for (name, n, edges) in [
        ("ring", 100, ring),
        ("star", 40, star),
        ("isolated", 200, vec![]),
    ] {
        let mut l = layout_new(n, 2, &p);
        let early = (0..30)
            .map(|_| layout_step(&mut l, &edges, &p))
            .last()
            .unwrap();
        let late = (0..1500)
            .map(|_| layout_step(&mut l, &edges, &p))
            .last()
            .unwrap();
        assert!(
            late / (n as f32) < 0.01,
            "{name}: per-node energy {} -> {}",
            early / n as f32,
            late / n as f32
        );
    }
}

#[test]
fn degenerate_layouts_do_not_panic() {
    let p = params_default();
    for n in [0, 1, 2] {
        let l = run(n, &[], 5, 1, &p);
        assert_eq!(l.x.len(), n);
    }
}
