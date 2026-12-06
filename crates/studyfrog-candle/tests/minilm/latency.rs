//! The latency budget for comparing a thirty-word answer with the semantic runtime.

use std::time::Instant;

use studyfrog_slm::score::score_answer;

use super::support::{cmp, load, rss_mb};

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "needs a release build: debug candle is far too slow"
)]
fn comparing_a_thirty_word_answer_fits_the_latency_budget() {
    let Some(m) = load() else { return };
    let reference =
        "Mitochondria produce most of the chemical energy a cell needs in the form of ATP";
    let answer = "they are the part of the cell that makes ATP, so most of its usable energy comes from them";
    let rubric = [
        "ATP".to_owned(),
        "energy".to_owned(),
        "inside the cell".to_owned(),
    ];
    let c = studyfrog_slm::score::Comparison {
        rubric: &rubric,
        ..cmp(reference, answer)
    };
    for _ in 0..10 {
        score_answer(&m, &c).unwrap(); // warm up
    }
    let mut ms: Vec<f64> = (0..200)
        .map(|_| {
            let t = Instant::now();
            score_answer(&m, &c).unwrap();
            t.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    ms.sort_by(f64::total_cmp);
    let (p50, p95) = (ms[99], ms[189]);
    println!(
        "compare latency: p50 {p50:.1} ms, p95 {p95:.1} ms, max {:.1} ms, RSS {:.0} MB",
        ms[199],
        rss_mb()
    );
    assert!(p95 < 150.0, "p95 {p95} ms is over the 150 ms budget");
}
