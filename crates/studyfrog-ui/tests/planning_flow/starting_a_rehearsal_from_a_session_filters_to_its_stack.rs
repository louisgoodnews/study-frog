use super::*;

#[test]
pub(super) fn starting_a_rehearsal_from_a_session_filters_to_its_stack() {
    let (_vault, mut model, mut worker) = opened("cal-run");
    send(
        &mut model,
        &mut worker,
        Msg::Vault(MsgVault::Navigate(Screen::Calendar)),
    );
    plan(&mut model, &mut worker, PlanMsg::New);
    plan(
        &mut model,
        &mut worker,
        PlanMsg::Form(FormEdit::Title("Drill".into())),
    );
    plan(
        &mut model,
        &mut worker,
        PlanMsg::Form(FormEdit::Stack(Some(Uid(1)))),
    );
    plan(&mut model, &mut worker, PlanMsg::Save);
    let id = model.state.planner.sessions[0].id;
    plan(&mut model, &mut worker, PlanMsg::Rehearse(id));
    assert_eq!(model.state.screen, Screen::Rehearse);
    assert_eq!(model.state.rehearse.form.stacks, [Uid(1)]);
}
