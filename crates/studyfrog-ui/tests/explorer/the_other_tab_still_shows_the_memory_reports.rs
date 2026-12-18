use super::*;

#[test]
pub(super) fn the_other_tab_still_shows_the_memory_reports() {
    let mut m = model(Scope::Vault);
    apply(&mut m, Msg::Explorer(ExplorerMsg::Tab(ReportTab::Memory)));
    let mut h = harness(m);
    h.run_steps(2);
    assert!(h.query_by_label("Computing the reports…").is_some());
    assert!(
        h.query_by_label("Reviews").is_none(),
        "the performance tiles are on the other tab"
    );
}

#[test]
pub(super) fn a_failure_is_reported_and_the_last_numbers_stay() {
    let mut m = model(Scope::Vault);
    apply(
        &mut m,
        Msg::Explorer(ExplorerMsg::Loaded(Err("disk".into()))),
    );
    assert!(m.state.notice.as_ref().unwrap().text.contains("disk"));
    assert!(m.state.explorer.data.is_some());
}
