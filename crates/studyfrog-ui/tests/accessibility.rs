#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Accessibility audit of every screen through the AccessKit tree.
use studyfrog_ui::msg::MsgVault;

mod common;

use common::views::{assert_all_named, harness, open_model};
use eframe::egui::accesskit::Role;
use egui_kittest::kittest::{NodeT, Queryable};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::state::{NoticeKind, Screen};

#[test]
fn every_control_on_every_screen_has_an_accessible_name() {
    let mut welcome = Model::default();
    welcome.state.app.recent = vec!["/v/old".into()];
    let mut h = harness(welcome);
    h.run();
    assert_all_named(&h, "welcome");

    // The vault dialog is where the path field lives now.
    let mut dialog = Model::default();
    dialog.state.app.recent = vec!["/v/old".into()];
    dialog.state.modal = Some(studyfrog_ui::modal::Modal::Vault);
    let mut h = harness(dialog);
    h.run();
    assert_all_named(&h, "vault dialog");
    let field = h.get_by_role(Role::TextInput);
    assert_eq!(
        field.accesskit_node().label().as_deref(),
        Some("Vault folder"),
        "the path field is labelled"
    );

    for screen in [
        Screen::Library,
        Screen::Rehearse,
        Screen::Settings,
        Screen::Diary,
    ] {
        let mut m = open_model();
        apply(&mut m, Msg::Vault(MsgVault::Navigate(screen)));
        m.state.notice = Some(studyfrog_ui::state::Notice {
            kind: NoticeKind::Error,
            text: "x".into(),
        });
        let mut h = harness(m);
        h.run();
        assert_all_named(&h, &format!("{screen:?}"));
        assert!(
            h.query_all_by_role(Role::Button).count() >= 4,
            "{screen:?}: nav, close and dismiss are buttons"
        );
    }
}

#[test]
fn the_trash_section_names_each_row_and_empty_button() {
    use studyfrog_ui::app_settings_ui::{SettingsTab, SettingsTabMsg};
    use studyfrog_ui::trash_ui::TrashRow;
    let mut m = open_model();
    apply(&mut m, Msg::Vault(MsgVault::Navigate(Screen::Settings)));
    apply(
        &mut m,
        Msg::SettingsTab(SettingsTabMsg::Select(SettingsTab::Data)),
    );
    m.state.trash.rows = Some(vec![TrashRow {
        id: "t1".into(),
        paths: "Notes/a.md".into(),
        deleted: "2026-12-01".into(),
        days_left: 11,
    }]);
    let mut h = harness(m);
    h.run();
    assert_all_named(&h, "settings data tab with a trashed item");
    assert!(
        h.query_all_by_role(Role::Button).any(|n| n
            .accesskit_node()
            .label()
            .is_some_and(|l| l.contains("Notes/a.md"))),
        "each row's buttons name the item they act on"
    );
}

#[test]
fn the_rehearsal_hint_collapsible_and_review_note_have_accessible_names() {
    use common::runs::finished_hinted_run;
    use common::views::running_model;
    use studyfrog_core::review::Rating;
    use studyfrog_core::run::RunMode;
    use studyfrog_core::uid::Uid;
    use studyfrog_rehearsal::input::Action;
    use studyfrog_service::content::ItemContent;
    use studyfrog_ui::msg::MsgRehearsal;

    let mut active = running_model(RunMode::Flip);
    let content = ItemContent {
        title: "Numbers".into(),
        prompt: "Count".into(),
        answer: "One, two, three".into(),
        hint: "Start with 1.".into(),
        ..Default::default()
    };
    apply(
        &mut active,
        Msg::Rehearsal(MsgRehearsal::ItemLoaded(Uid(1), Ok(content))),
    );
    let mut h = harness(active);
    h.run();
    assert_all_named(&h, "rehearsal with closed hint collapsible");
    assert!(
        h.query_by_label("Hint").is_some(),
        "the hint collapsible is exposed in the AccessKit tree with label 'Hint'"
    );

    let mut opened = running_model(RunMode::Flip);
    let content = ItemContent {
        title: "Numbers".into(),
        prompt: "Count".into(),
        answer: "One, two, three".into(),
        hint: "Start with 1.".into(),
        ..Default::default()
    };
    apply(
        &mut opened,
        Msg::Rehearsal(MsgRehearsal::ItemLoaded(Uid(1), Ok(content))),
    );
    apply(
        &mut opened,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::OpenHint)),
    );
    apply(
        &mut opened,
        Msg::Rehearsal(MsgRehearsal::RunAction(Action::Flip)),
    );
    let mut h = harness(opened);
    h.run();
    assert_all_named(&h, "rehearsal with opened hint and lowered rating buttons");

    let review = finished_hinted_run(12.0, Some(Rating::Good), Rating::Good);
    let mut h = harness(review);
    h.run();
    assert_all_named(&h, "finished run review after opened hint");
}
