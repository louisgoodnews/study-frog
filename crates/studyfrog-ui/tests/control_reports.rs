#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The reports command of the control protocol: the tab words, and the figures each tab answers with
//! (STORY-0124, EPIC-064).

mod common;
mod control_common;

use control_common::*;
use studyfrog_ui::control_cmd::Command;
use studyfrog_ui::control_cmd::{Class, class_of};
use studyfrog_ui::control_parse::parse_request;
use studyfrog_ui::explorer_ui::ReportTab;

const TABS: [&str; 10] = [
    "performance",
    "memory",
    "familiarity",
    "calibration",
    "cognitive",
    "runs",
    "habits",
    "leeches",
    "workload",
    "bio",
];

#[test]
fn reports_words_parse_and_read() {
    assert_eq!(
        parse_request("reports cognitive").unwrap().cmd,
        Command::Reports(Some(ReportTab::Cognitive))
    );
    assert_eq!(
        parse_request("reports tab leeches").unwrap().cmd,
        Command::Reports(Some(ReportTab::Leeches))
    );
    assert_eq!(
        parse_request("reports").unwrap().cmd,
        Command::Reports(None)
    );
    assert!(parse_request("reports nope").is_err());
    assert_eq!(class_of(&Command::Reports(None)), Class::Read);
}

#[test]
fn each_tab_answers_with_its_figures() {
    let (vault, logs) = (sample_vault("ctl-reports"), temp_dir("ctl-reports-logs"));
    let mut e = engine(&vault.path, &logs.path, policy_default());
    for tab in TABS {
        let r = ask(&mut e, &format!("reports {tab}"));
        assert_eq!(r["ok"], true, "{tab}: {r}");
        assert_eq!(r["result"]["tab"], tab, "{r}");
        assert!(r["result"]["reviews"].is_number(), "{tab}: {r}");
        assert!(r["result"]["figures"].is_object(), "{tab}: {r}");
    }
    let cognitive = ask(&mut e, "reports cognitive");
    assert!(
        cognitive["result"]["figures"]["answers"].is_number(),
        "{cognitive}"
    );
    assert!(
        cognitive["result"]["figures"]["weekly_pass"].is_array(),
        "{cognitive}"
    );
    let memory = ask(&mut e, "reports memory");
    assert!(
        memory["result"]["figures"]["retention"].is_array(),
        "{memory}"
    );
}

#[test]
fn a_bare_reports_answers_the_tab_on_screen() {
    let (vault, logs) = (
        sample_vault("ctl-reports-bare"),
        temp_dir("ctl-reports-bare-logs"),
    );
    let mut e = engine(&vault.path, &logs.path, policy_default());
    ask(&mut e, "reports workload");
    let r = ask(&mut e, "reports");
    assert_eq!(r["result"]["tab"], "workload", "{r}");
    assert!(r["result"]["figures"]["days"].is_array(), "{r}");
}

#[test]
fn reports_bio_loads_persisted_bio_events() {
    use studyfrog_core::bio::{BioEvent, BioKind};
    use studyfrog_core::time::UnixMs;
    use studyfrog_core::uid::Uid;

    let (vault, logs) = (
        sample_vault("ctl-reports-bio"),
        temp_dir("ctl-reports-bio-logs"),
    );
    {
        let _init = engine(&vault.path, &logs.path, policy_default());
    }
    let db_path = vault.path.join(".studyfrog/index.sqlite");
    {
        let conn = rusqlite::Connection::open(&db_path).unwrap();
        studyfrog_store::bio::insert_bio_event(
            &conn,
            &BioEvent {
                uid: Uid(901),
                kind: BioKind::Drink,
                at_ms: UnixMs(1_800_000_050_000),
                end_ms: None,
                label: Some("Water".to_owned()),
                amount: Some("300 ml".to_owned()),
                note: None,
            },
        )
        .unwrap();
    }
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let r = ask(&mut e, "reports bio");
    assert_eq!(r["ok"], true, "{r}");
    assert_eq!(r["result"]["tab"], "bio", "{r}");
    assert!(r["result"]["figures"].is_object(), "{r}");
    assert_eq!(r["result"]["figures"]["events_count"], 1, "{r}");
    assert_eq!(r["result"]["figures"]["drink_count_24h"], 1, "{r}");

    let bare = ask(&mut e, "reports");
    assert_eq!(bare["result"]["tab"], "bio", "{bare}");
    assert_eq!(bare["result"]["figures"]["events_count"], 1, "{bare}");
}
