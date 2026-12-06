//! The semantic runtime must beat the lexical one on the labelled answers.

use std::time::Instant;

use studyfrog_slm::lexical::Lexical;
use studyfrog_slm::runtime::SlmRuntime;
use studyfrog_slm::score::{Verdict, score_answer};

use super::labelled::LABELLED;
use super::support::{cmp, load, rss_mb};

fn accuracy<R: SlmRuntime>(rt: &R, min: f32) -> (usize, Vec<f32>) {
    let mut right = 0;
    let mut values = Vec::new();
    for (r, a, want) in LABELLED {
        let s = score_answer(
            rt,
            &studyfrog_slm::score::Comparison {
                min_score: min,
                ..cmp(r, a)
            },
        )
        .unwrap();
        values.push(s.value);
        right += usize::from((s.verdict == Verdict::Correct) == want);
    }
    (right, values)
}

#[test]
#[cfg_attr(
    debug_assertions,
    ignore = "needs a release build: debug candle is far too slow"
)]
fn the_semantic_runtime_beats_the_lexical_one_on_paraphrases() {
    let before = rss_mb();
    let started = Instant::now();
    let Some(m) = load() else { return };
    println!(
        "load: {:.0} ms, RSS {:.0} MB -> {:.0} MB",
        started.elapsed().as_secs_f64() * 1e3,
        before,
        rss_mb()
    );
    let (sem, sem_values) = accuracy(&m, 0.55);
    let (lex, lex_values) = accuracy(&Lexical, 0.55);
    println!("semantic ({sem}/10): {sem_values:.2?}\nlexical  ({lex}/10): {lex_values:.2?}");
    assert!(sem == 10 && sem > lex, "semantic {sem}, lexical {lex}");
}
