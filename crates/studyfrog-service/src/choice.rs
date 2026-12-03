//! Grading a choice answer in a rehearsal run (STORY-0221). The options come from the item's
//! prompt (`studyfrog-md`), the grade from the mock exam's rules (`studyfrog-rehearsal`), and the
//! suggested rating from the verdict, as a typed answer's is.

use studyfrog_core::choice_grading::{ChoiceGrading, choice_grading_label, choice_grading_name};
use studyfrog_core::uid::Uid;
use studyfrog_md::choice::{
    ChoiceBlock, correct_count, correct_indices, is_multiple, parse_choice,
};
use studyfrog_md::doc::Doc;
use studyfrog_rehearsal::choice_grade::{ChoiceGrade, ChoiceKey, grade_choice_with};
use studyfrog_slm::rating::suggested_rating;
use studyfrog_slm::score::{Score, Verdict};

use crate::compare::Scored;
use crate::content::load_doc;
use crate::session::{ServiceError, VaultSession};

/// A graded choice answer.
#[derive(Debug, Clone, PartialEq)]
pub struct ChoiceScored {
    /// The grade. Its `given` text is the answer to submit to the run.
    pub grade: ChoiceGrade,
    /// The score and suggested rating, recorded as a typed answer's are.
    pub scored: Scored,
}

/// The engine text of a choice answer's score; its rule is named in brackets.
pub const CHOICE_ENGINE: &str = "choice";

/// Grade `picked` (one flag per option, in option order) for item `uid` under `scheme` (STORY-0231).
///
/// A card's choice block is its front; a question's is its prompt. Returns an error when the item
/// is not a card or question, or when its prompt is not a usable choice block. The score is the
/// credited fraction; full credit is Correct (suggests Good), some credit Partial (Hard), none
/// Incorrect (Again).
pub fn grade_choice_answer(
    session: &VaultSession,
    uid: Uid,
    picked: &[bool],
    scheme: ChoiceGrading,
) -> Result<ChoiceScored, ServiceError> {
    let doc = load_doc(session, uid)?;
    let block = choice_block(&doc, uid)?;
    let key = ChoiceKey {
        options: block.options.iter().map(|o| o.text.clone()).collect(),
        correct_indices: correct_indices(&block),
    };
    let grade = grade_timed(&key, picked, scheme).ok_or_else(|| {
        ServiceError::Invalid("the choice block has no correct option".to_owned())
    })?;
    let mode = if grade.multiple { "multiple" } else { "single" };
    studyfrog_logging::info!(
        correct = %grade.correct,
        fraction = %grade.fraction,
        scheme = %choice_grading_name(scheme),
        mode = %mode,
        "choice answer graded for {:?}",
        uid,
    );
    let verdict = verdict_of(grade.fraction);
    let score = Score {
        value: grade.fraction,
        verdict,
        rubric_hits: Vec::new(),
    };
    let scored = Scored {
        score,
        rating: suggested_rating(verdict),
        engine: format!("{CHOICE_ENGINE} ({} rule)", choice_grading_label(scheme)),
    };
    Ok(ChoiceScored { grade, scored })
}

/// The verdict of a credited fraction: full credit is Correct, some is Partial, none Incorrect.
fn verdict_of(fraction: f32) -> Verdict {
    if fraction >= 1.0 {
        Verdict::Correct
    } else if fraction > 0.0 {
        Verdict::Partial
    } else {
        Verdict::Incorrect
    }
}

/// The rule named in a choice score's engine text, as in "Zapechelnyuk rule"; `None` for other engines.
pub fn choice_rule_text(engine: &str) -> Option<&str> {
    engine
        .strip_prefix(CHOICE_ENGINE)?
        .strip_prefix(" (")?
        .strip_suffix(')')
}

/// The choice block of a card (its front) or a question (its prompt), logged when it is parsed.
fn choice_block(doc: &Doc, uid: Uid) -> Result<ChoiceBlock, ServiceError> {
    let text = match doc {
        Doc::Card(card) => &card.front,
        Doc::Question(question) => &question.prompt,
        _ => {
            return Err(ServiceError::Invalid(
                "only cards and questions take choice answers".to_owned(),
            ));
        }
    };
    let block = parse_choice(text).map_err(|e| {
        log_rejected(uid, &e);
        ServiceError::Invalid(format!("choice block: {e}"))
    })?;
    let shape = if is_multiple(&block) {
        "multiple"
    } else {
        "single"
    };
    studyfrog_logging::debug!(
        "parsed {} options, {} correct, {}",
        block.options.len(),
        correct_count(&block),
        shape,
    );
    studyfrog_debugging::check(
        "choice",
        block.options.len() >= 2,
        "a choice block needs at least two options",
    );
    studyfrog_debugging::dump("choice", "parsed choice block", &block);
    Ok(block)
}

/// Logs a choice block that did not parse. One log call per function keeps `choice_block` below
/// clippy's complexity limit, which counts each log macro heavily on Linux.
fn log_rejected(uid: Uid, e: &impl std::fmt::Display) {
    studyfrog_logging::warn!("rejected choice block for {uid:?}: {e}");
}

/// [`grade_choice_with`] timed at Debug level.
fn grade_timed(key: &ChoiceKey, picked: &[bool], scheme: ChoiceGrading) -> Option<ChoiceGrade> {
    let _timer = studyfrog_debugging::timed("choice", "grade");
    grade_choice_with(key, picked, scheme)
}
