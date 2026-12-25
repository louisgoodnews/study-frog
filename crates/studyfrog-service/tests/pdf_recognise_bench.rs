#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Benchmark for 200-stroke 20-line PDF handwriting collection and recognition against DEC-0099's 60 s budget.

use std::time::{Duration, Instant};

use studyfrog_config::pdf_ink::{InkPoint, Stroke};
use studyfrog_service::pdf_recognise::{collect_page, convert_page};
use studyfrog_slm::recogniser::{InputLine, RecogniseError, Recogniser};

struct FastRecogniser;

impl Recogniser for FastRecogniser {
    fn name(&self) -> &str {
        "bench-fast-recogniser"
    }

    fn recognise_line(&self, line: &InputLine) -> Result<String, RecogniseError> {
        Ok(format!("line-{}", line.strokes.len()))
    }
}

fn page_200_strokes_20_lines() -> Vec<Stroke> {
    let mut strokes = Vec::with_capacity(200);
    for line in 0..20_usize {
        let y = 60.0 + (line as f32) * 32.0;
        for word in 0..10_usize {
            let id = (line * 10 + word + 1) as u32;
            let x = 40.0 + (word as f32) * 48.0;
            strokes.push(Stroke {
                id,
                page: 0,
                color: "black".to_owned(),
                width: 1.5,
                points: vec![
                    InkPoint { x, y, ms: None },
                    InkPoint {
                        x: x + 16.0,
                        y: y + 8.0,
                        ms: None,
                    },
                    InkPoint {
                        x: x + 32.0,
                        y,
                        ms: None,
                    },
                ],
                pointer: None,
            });
        }
    }
    strokes
}

#[test]
#[ignore]
fn measure_200_stroke_20_line_page_recognise_budget() {
    let strokes = page_200_strokes_20_lines();
    let collect_start = Instant::now();
    let collected = collect_page(&strokes, 0);
    let collect_elapsed = collect_start.elapsed();

    let convert_start = Instant::now();
    let text = convert_page(&strokes, 0, &FastRecogniser).unwrap();
    let convert_elapsed = convert_start.elapsed();

    println!(
        "200-stroke 20-line bench: lines={}, collect={:?}, convert={:?}, chars={}",
        collected.lines.len(),
        collect_elapsed,
        convert_elapsed,
        text.len()
    );
    assert_eq!(collected.lines.len(), 20);
    assert!(
        convert_elapsed < Duration::from_secs(60),
        "exceeded DEC-0099 60s budget: {convert_elapsed:?}"
    );
}
