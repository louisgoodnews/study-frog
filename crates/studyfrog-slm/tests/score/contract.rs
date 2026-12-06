//! Accepted answers, rubric points, and the empty-answer short cut.

use studyfrog_slm::lexical::Lexical;
use studyfrog_slm::runtime::{SlmError, SlmRuntime};
use studyfrog_slm::score::{Comparison, Verdict, score_answer};

use super::{cmp, lexical};

#[test]
fn accepted_answers_and_rubric_points_change_the_score() {
    let reference = "photosynthesis converts light into chemical energy";
    let answer = "plants make sugar from carbon dioxide";
    let alone = lexical(reference, answer).value;
    let accepted = ["plants make sugar from carbon dioxide and water".to_owned()];
    let with_accepted = score_answer(
        &Lexical,
        &Comparison {
            accepted: &accepted,
            ..cmp(reference, answer)
        },
    )
    .unwrap();
    assert!(
        with_accepted.value > alone,
        "a closer accepted answer raises the score"
    );

    let rubric = [
        "carbon dioxide".to_owned(),
        "chlorophyll absorbs light".to_owned(),
    ];
    let s = score_answer(
        &Lexical,
        &Comparison {
            rubric: &rubric,
            ..cmp(reference, answer)
        },
    )
    .unwrap();
    assert_eq!(s.rubric_hits, [true, false], "one of two points is covered");
}

#[test]
fn nothing_typed_scores_zero_and_asks_nothing_of_the_runtime() {
    struct Never;
    impl SlmRuntime for Never {
        fn name(&self) -> &str {
            "never"
        }

        fn pivot(&self) -> f32 {
            0.7
        }

        fn embed(&self, _: &[&str]) -> Result<Vec<Vec<f32>>, SlmError> {
            Err(SlmError::Unavailable("must not be called".into()))
        }
    }
    let rubric = ["a".to_owned()];
    let s = score_answer(
        &Never,
        &Comparison {
            rubric: &rubric,
            ..cmp("x", "   \n ")
        },
    )
    .unwrap();
    assert_eq!(
        (s.value, s.verdict, s.rubric_hits),
        (0.0, Verdict::Incorrect, vec![false])
    );
}
