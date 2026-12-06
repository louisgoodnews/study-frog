//! A second runtime with fixed vectors: scoring must not depend on which runtime it gets.

use std::collections::HashMap;

use studyfrog_slm::runtime::{SlmError, SlmRuntime};
use studyfrog_slm::score::{Verdict, score_answer};

use super::cmp;

/// A runtime with fixed vectors per text: proves scoring does not care which runtime it gets.
struct Table(HashMap<&'static str, Vec<f32>>);

impl SlmRuntime for Table {
    fn name(&self) -> &str {
        "table"
    }

    fn pivot(&self) -> f32 {
        0.7
    }

    fn embed(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>, SlmError> {
        texts
            .iter()
            .map(|t| {
                self.0
                    .get(t)
                    .cloned()
                    .ok_or_else(|| SlmError::Failed(format!("unknown text {t}")))
            })
            .collect()
    }
}

#[test]
fn a_second_runtime_drives_the_same_scoring_logic() {
    let t = Table(HashMap::from([
        ("paris", vec![1.0, 0.0]),
        ("the french capital", vec![0.8, 0.6]),
        ("lyon", vec![0.0, 1.0]),
    ]));
    let near = score_answer(&t, &cmp("paris", "the french capital")).unwrap();
    assert!((near.value - 0.8).abs() < 1e-6);
    assert_eq!(near.verdict, Verdict::Correct);
    let far = score_answer(&t, &cmp("paris", "lyon")).unwrap();
    assert_eq!((far.value, far.verdict), (0.0, Verdict::Incorrect));
    let err = score_answer(&t, &cmp("paris", "rome")).unwrap_err();
    assert!(
        err.to_string().contains("rome"),
        "a runtime failure reaches the caller"
    );
}
