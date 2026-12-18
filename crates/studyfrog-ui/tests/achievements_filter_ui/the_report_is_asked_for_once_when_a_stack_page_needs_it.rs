use super::*;

#[test]
pub(super) fn the_report_is_asked_for_once_when_a_stack_page_needs_it() {
    let mut m = open_model();
    apply(
        &mut m,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french".into()))),
    );
    let first = apply(&mut m, Msg::Achievements(AchievementsMsg::Wanted));
    assert_eq!(first, [Effect::Reports(EffectReports::CheckAchievements)]);
    let second = apply(&mut m, Msg::Achievements(AchievementsMsg::Wanted));
    assert!(second.is_empty(), "asked for once");
    let mut h = harness(m);
    h.run_steps(4);
    assert!(
        h.state()
            .1
            .iter()
            .all(|e| *e != Effect::Reports(EffectReports::CheckAchievements)),
        "the page does not ask again while the report is on its way"
    );
}
