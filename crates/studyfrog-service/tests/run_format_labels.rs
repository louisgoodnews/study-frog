#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The report labels name a run by its mode and whether it is a cloze run (STORY-0259).

use studyfrog_core::run::RunMode;
use studyfrog_service::run_history::format_label;

#[test]
fn the_reports_name_a_cloze_run() {
    assert_eq!(format_label(RunMode::Flip, true), "Cloze (retrieval)");
    assert_eq!(format_label(RunMode::Answer, true), "Cloze (retrieval)");
    assert_eq!(format_label(RunMode::Answer, false), "Type (retrieval)");
    assert_eq!(format_label(RunMode::Exam, false), "Exam (retrieval)");
    assert_eq!(format_label(RunMode::Exam, true), "Exam (retrieval)");
    assert_eq!(format_label(RunMode::Match, false), "Match (recognition)");
    assert_eq!(format_label(RunMode::Flip, false), "Flip (retrieval)");
}
