#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0290: a failed model call during a lecture turn stores no teacher turn.

mod classroom_common;

use classroom_common::*;

use studyfrog_agent::lecture_prompt::PromptMessage;
use studyfrog_service::classroom_context::Lecture;
use studyfrog_service::classroom_turns::advance_segment;

#[test]
fn a_failed_model_call_stores_no_teacher_turn() {
    let (_d, s) = vault("failure");
    let id = start(&s);
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let mut down = |_: &[PromptMessage]| -> Result<String, String> {
        Err("the model is not running".to_owned())
    };
    let err = advance_segment(&lecture, &mut down, AT).unwrap_err();
    assert!(format!("{err:?}").contains("not running"));
    assert!(stored(&s, id).turns.is_empty());
}
