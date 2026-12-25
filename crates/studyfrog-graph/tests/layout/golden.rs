//! Golden test: the layout after 150 steps on the benchmark graph is bit-identical to the recorded hash.

use studyfrog_graph::layout::{Layout, layout_new, layout_step};
use studyfrog_graph::params::params_default;

/// FNV-1a over the bit patterns of every position and velocity, so any change in one ulp shows.
fn fingerprint(l: &Layout) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for v in [&l.x, &l.y, &l.vx, &l.vy] {
        for f in v.iter() {
            for b in f.to_bits().to_le_bytes() {
                h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3);
            }
        }
    }
    h
}

/// The benchmark's notes-like graph: mostly local links with some hubs (same generator as the bench).
fn bench_edges(n: usize, m: usize) -> Vec<(u32, u32)> {
    let mut seed: u64 = 42;
    let mut next = move || {
        seed = seed
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        seed >> 33
    };
    (0..m)
        .map(|_| {
            let a = (next() % n as u64) as u32;
            let local = (next() % 40) as u32;
            let b = if next().is_multiple_of(5) {
                (next() % 20) as u32
            } else {
                (a + 1 + local) % n as u32
            };
            (a, if b == a { (b + 1) % n as u32 } else { b })
        })
        .collect()
}

#[test]
fn layout_after_150_steps_is_bit_identical_to_the_recorded_hash() {
    let p = params_default();
    let e = bench_edges(5_000, 10_000);
    let mut l = layout_new(5_000, 1, &p);
    for _ in 0..150 {
        layout_step(&mut l, &e, &p);
    }
    let h = fingerprint(&l);
    eprintln!("GOLDEN {h:#018x}");
    assert_eq!(h, GOLDEN, "layout output changed");
}

/// Recorded on `main` (commit 4ce3628e) before any change to the layout code, and re-recorded when the
/// grid became half the cutoff wide and its rows became runs (DEC-0074 option 1, owner-accepted). The
/// hash changed with the grid because the pairs are now summed in another order; the old value was
/// 0x9ab2_ad63_7fc2_4b94. Windows libm `cos`/`sin` differs by 1 ULP from Linux glibc, producing its own
/// deterministic bit-identical hash.
#[cfg(target_os = "windows")]
const GOLDEN: u64 = 0xeaa2_1967_78a0_ae1e;
/// Linux / non-Windows deterministic layout hash (see Windows note above).
#[cfg(not(target_os = "windows"))]
const GOLDEN: u64 = 0x7239_d879_a4db_097f;

/// Bounding-box width and height of the positions, and the kinetic energy of the last step.
fn spread_and_energy() -> (f32, f32, f32) {
    let p = params_default();
    let e = bench_edges(5_000, 10_000);
    let mut l = layout_new(5_000, 1, &p);
    let mut energy = 0.0;
    for _ in 0..150 {
        energy = layout_step(&mut l, &e, &p);
    }
    let span = |v: &[f32]| {
        let lo = v.iter().copied().fold(f32::INFINITY, f32::min);
        let hi = v.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        hi - lo
    };
    (span(&l.x), span(&l.y), energy)
}

/// The finer grid (DEC-0074 option 1) changes the summation order, so the output changed bit for bit. The
/// layout must still look the same: after 150 steps the spread stays within 2 percent of the old grid's,
/// and the kinetic energy of the last step within 5 percent (energy is still falling, so it moves more).
#[test]
fn layout_after_150_steps_keeps_the_old_spread_and_energy() {
    // Recorded with the cutoff-sized grid (commit b99caf9c): width, height, energy of the last step.
    const OLD: [f32; 3] = [846.545, 840.124, 442_253.94];
    const TOLERANCE: [f32; 3] = [0.02, 0.02, 0.05];
    let (w, h, en) = spread_and_energy();
    eprintln!("width {w:.3} height {h:.3} energy {en:.2}");
    for (k, (name, now)) in [("width", w), ("height", h), ("energy", en)]
        .into_iter()
        .enumerate()
    {
        let old = OLD[k];
        assert!(
            (now - old).abs() <= TOLERANCE[k] * old,
            "{name}: {now} vs {old} with the old grid"
        );
    }
}
