//! Settings from a TOML file into the view and the library.

use super::helpers::db;
use super::helpers::setting;
use crate::common::vault::{note, stack, write};
use studyfrog_core::scheduler::Scheduler;
use studyfrog_core::settings::StackSettings;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::format_ulid;
use studyfrog_store::library::build_library;
use studyfrog_store::reindex::reindex;
use studyfrog_store::scan::scan_vault;

#[test]
fn settings_flow_from_toml_into_the_view_and_the_library() {
    let dir = crate::common::temp_dir("cfg");
    let r = &dir.path;
    write(r, "deck/_stack.md", &stack(1, "Deck"));
    write(
        r,
        "deck/_stack.toml",
        "# note\nscheduler = \"sm2\"\nrequest_retention = 0.85\ndaily_new_limit = 5\n",
    );
    write(r, "deck/a.md", &note(2, "A", ""));
    write(r, "plain/_stack.md", &stack(3, "Plain"));
    write(r, "orphan/_stack.toml", "daily_new_limit = 99\n");
    let mut conn = db();

    let report = reindex(&mut conn, r).unwrap();
    assert_eq!(
        (report.configs_updated, report.configs_invalid),
        (1, 0),
        "only stack folders count: {report:?}"
    );
    let deck = setting(&conn, "deck").unwrap();
    assert_eq!(
        (
            deck.0,
            deck.1.as_deref(),
            deck.2.map(|x| x as f32),
            deck.3,
            deck.4
        ),
        (
            format_ulid(Uid(1)),
            Some("sm2"),
            Some(0.85_f32),
            Some(5),
            None
        )
    );
    let plain = setting(&conn, "plain").unwrap();
    assert_eq!((plain.1, plain.3), (None, None), "no toml: defaults");
    assert!(
        setting(&conn, "orphan").is_none(),
        "a toml without a _stack.md is not a stack"
    );

    let lib = build_library(&scan_vault(r).unwrap());
    let deck = lib
        .stacks
        .items
        .iter()
        .find(|s| s.meta.uid == Uid(1))
        .unwrap();
    assert_eq!(
        deck.settings,
        StackSettings {
            scheduler: Some(Scheduler::Sm2),
            request_retention: Some(0.85),
            daily_new_limit: Some(5),
            daily_review_limit: None,
            familiarity: None,
            presentation: None,
            format_comparison: None,
        }
    );
    assert_eq!(
        reindex(&mut conn, r).unwrap().configs_updated,
        0,
        "unchanged files are not re-read"
    );
}
