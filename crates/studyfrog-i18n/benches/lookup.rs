//! Lookup cost per frame: 1, 100 and 450 `t` calls over keys built before the timed loop, so the
//! figure is the lookup itself. The catalogue holds 450 generated messages (fixed text, comparable runs).

#![allow(missing_docs)] // `criterion_group!` generates an undocumented public function

use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};
use studyfrog_i18n::{Catalogue, load_catalogue, t};

const MESSAGES: usize = 450;

/// English text for `MESSAGES` generated keys, one `key-N = text N` line each.
fn generated_source() -> String {
    (0..MESSAGES)
        .map(|n| format!("key-{n} = text number {n}\n"))
        .collect()
}

/// The keys of the generated catalogue, built once outside the timed loop.
fn keys() -> Vec<String> {
    (0..MESSAGES).map(|n| format!("key-{n}")).collect()
}

/// One simulated frame: `count` lookups of the first `count` keys.
fn frame(catalogue: &Catalogue, keys: &[String], count: usize) -> usize {
    keys.iter()
        .take(count)
        .map(|key| t(catalogue, key).len())
        .sum()
}

fn bench_lookup(c: &mut Criterion) {
    let source = generated_source();
    let catalogue = load_catalogue("en", &[("en", source.as_str())])
        .unwrap_or_else(|e| panic!("generated source loads: {e}"));
    let keys = keys();
    let mut group = c.benchmark_group("lookup_per_frame");
    for count in [1, 100, MESSAGES] {
        group.bench_function(format!("{count}_keys"), |b| {
            b.iter(|| black_box(frame(&catalogue, black_box(&keys), count)));
        });
    }
    group.finish();
}

criterion_group!(benches, bench_lookup);
criterion_main!(benches);
