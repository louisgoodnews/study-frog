#![allow(clippy::unwrap_used)]
use super::*;

#[test]
fn an_empty_lecture_and_no_history_still_gives_placeholders() {
    let msgs = teacher_messages("Dr. Lin", &[], "", &[], TeacherMove::NextSegment);
    assert!(msgs[1].content.contains("(no material)"));
    assert!(msgs[1].content.contains("(none yet)"));
}
