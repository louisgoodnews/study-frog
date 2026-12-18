use super::*;

#[test]
pub(super) fn a_failed_count_clears_the_roll_up_and_selecting_a_stack_asks_for_it() {
    let mut m = open_model();
    let fx = apply(
        &mut m,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french".into()))),
    );
    assert!(fx.iter().any(|e| matches!(
        e,
        studyfrog_ui::effect::Effect::Browse(EffectBrowse::LoadStatusCounts(_))
    )));
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::StatusCountsLoaded(Ok(vec![(Status::New, 4)]))),
    );
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::StatusCountsLoaded(Err("disk".into()))),
    );
    assert!(m.state.browser.status_counts.is_empty());
}
