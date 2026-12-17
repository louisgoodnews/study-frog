use super::*;

#[test]
pub(super) fn a_blank_draft_or_a_task_outside_the_users_work_is_refused_before_any_effect() {
    let (_vault, mut m, mut w) = started();
    let _cfg = online(&mut w);
    let solo = solo_task(&mut m, &mut w);
    open(&mut m, &mut w, solo);
    classroom(&mut m, ClassroomMsg::DraftEdit("   ".into()));
    let fx = classroom(&mut m, ClassroomMsg::TurnIn);
    assert!(fx.is_empty());
    assert_eq!(
        m.state.classroom.error.as_deref(),
        Some("Write your answer before you turn it in.")
    );

    classroom(&mut m, ClassroomMsg::GroupInput("Hello group".into()));
    let fx = classroom(&mut m, ClassroomMsg::SendGroup);
    assert!(fx.is_empty(), "a solo task has no group thread");
    assert_eq!(
        m.state.classroom.error.as_deref(),
        Some("Only a member of a group task can write to its group.")
    );

    let fx = classroom(&mut m, ClassroomMsg::AskGrade);
    assert!(fx.is_empty());
    assert_eq!(
        m.state.classroom.error.as_deref(),
        Some("Turn in your answer before the teacher grades it.")
    );
}
