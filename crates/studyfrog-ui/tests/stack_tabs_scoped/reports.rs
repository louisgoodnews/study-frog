//! The Reports tab of a stack reads the reports and shows the stack's familiarity.
use crate::common::flow::{opened, send};
use crate::common::views::{assert_all_named, harness};
use egui_kittest::kittest::Queryable;
use studyfrog_ui::msg::{Msg, MsgBrowse, MsgVault};
use studyfrog_ui::state::{Screen, Selection};

#[test]
fn the_reports_tab_reads_the_reports_and_shows_the_stacks_familiarity() {
    let (_v, mut model, mut worker) = opened("stack-reports");
    model.state.app.stack_tabs = vec!["french:reports".into()];
    send(
        &mut model,
        &mut worker,
        Msg::Vault(MsgVault::Navigate(Screen::Library)),
    );
    send(
        &mut model,
        &mut worker,
        Msg::Browse(MsgBrowse::Select(Selection::Stack("french".into()))),
    );
    assert!(
        model.state.reports.is_some(),
        "opening the tab built the reports"
    );
    let mut h = harness(model);
    h.run_steps(4);
    assert!(h.query_by_label("Familiarity").is_some());
    assert!(h.query_by_label_contains("French:").is_some());
    assert!(h.query_by_label("Open all reports").is_some());
    assert_all_named(&h, "stack reports");
}
