#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The UI-facing overview and the per-user app config.

mod common;

use common::vault::{card, note, stack, write};
use studyfrog_core::scheduler::Scheduler;
use studyfrog_core::settings::{AppSettings, with_opened_vault};
use studyfrog_core::uid::Uid;
use studyfrog_store::app_config::{app_config_dir, read_app_settings, write_app_settings};
use studyfrog_store::db::open_memory;
use studyfrog_store::migrate::migrate;
use studyfrog_store::overview::load_overview;
use studyfrog_store::reindex::reindex;
use studyfrog_store::schema::MIGRATIONS;

#[test]
fn overview_lists_stacks_counts_inbox_and_problems() {
    let dir = common::temp_dir("overview");
    let r = &dir.path;
    write(r, "french/_stack.md", &stack(1, "French"));
    write(
        r,
        "french/_stack.toml",
        "scheduler = \"sm2\"\ndaily_new_limit = 5\n",
    );
    write(r, "french/a.md", &card(10, "A", "q", "a"));
    write(r, "french/b.md", &card(11, "B", "q", "a"));
    write(r, "french/c.md", &note(12, "C", ""));
    write(r, "maths/_stack.md", &stack(2, "Maths"));
    write(r, "maths/_stack.toml", "daily_new_limit = oops\n");
    write(r, "loose.md", &note(13, "Loose", ""));
    write(r, "broken.md", "no front matter");
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    reindex(&mut conn, r).unwrap();

    let o = load_overview(&conn).unwrap();
    let rows: Vec<_> = o
        .stacks
        .iter()
        .map(|s| {
            (
                s.uid,
                s.title.as_str(),
                s.folder.as_str(),
                s.notes,
                s.cards,
                s.questions,
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            (Uid(1), "French", "french", 1, 2, 0),
            (Uid(2), "Maths", "maths", 0, 0, 0)
        ]
    );
    assert_eq!(
        (o.stacks[0].scheduler, o.stacks[0].daily_new_limit),
        (Some(Scheduler::Sm2), Some(5))
    );
    assert_eq!(o.inbox_items, 1);
    let problems: Vec<_> = o.problems.iter().map(|p| p.path.as_str()).collect();
    assert_eq!(
        problems,
        ["broken.md", "maths"],
        "a bad file and a bad _stack.toml"
    );
}

#[test]
fn app_config_dir_follows_xdg_rules() {
    // Compared as paths, so the separator is the platform's own.
    use std::path::{Path, PathBuf};
    assert_eq!(
        app_config_dir(Some("/x"), Some("/home/u")),
        Some(Path::new("/x").join("studyfrog"))
    );
    assert_eq!(
        app_config_dir(None, Some("/home/u")),
        Some(Path::new("/home/u").join(".config").join("studyfrog"))
    );
    assert_eq!(
        app_config_dir(Some(""), Some("/home/u")),
        Some(Path::new("/home/u").join(".config").join("studyfrog")),
        "empty counts as unset"
    );
    assert_eq!(app_config_dir(None, None), None::<PathBuf>);
}

#[test]
fn app_settings_persist_and_a_missing_file_means_defaults() {
    let dir = common::temp_dir("appcfg");
    let cfg = dir.path.join("nested/studyfrog");
    assert_eq!(read_app_settings(&cfg).unwrap(), AppSettings::default());
    let s = with_opened_vault(
        &with_opened_vault(&AppSettings::default(), "/a"),
        "/b c/\"d\"",
    );
    write_app_settings(&cfg, &s).unwrap();
    assert_eq!(read_app_settings(&cfg).unwrap(), s);
    assert!(
        !cfg.join("app.toml.tmp").exists(),
        "the temporary file is gone"
    );
    std::fs::write(cfg.join("app.toml"), "vault = 5\n").unwrap();
    assert!(read_app_settings(&cfg).is_err());
}

#[test]
fn the_link_graph_resolves_titles_once_per_pair_and_drops_junk() {
    use studyfrog_store::overview::load_link_graph;
    let dir = common::temp_dir("graph");
    let r = &dir.path;
    write(r, "s/_stack.md", &stack(1, "S"));
    write(
        r,
        "s/a.md",
        &note(
            10,
            "Alpha",
            "to [[beta]] and [[GAMMA]], again [[Beta]], itself [[Alpha]], nothing [[Nowhere]]\n",
        ),
    );
    write(r, "s/b.md", &note(11, "Beta", "back to [[Alpha]]\n"));
    write(r, "s/c.md", &note(12, "Gamma", "no links\n"));
    write(
        r,
        "s/code.md",
        &note(13, "Quiet", "`[[Alpha]]` is only code\n"),
    );
    let mut conn = open_memory().unwrap();
    migrate(&mut conn, MIGRATIONS).unwrap();
    reindex(&mut conn, r).unwrap();

    let g = load_link_graph(&conn).unwrap();
    let titles: Vec<_> = g.nodes.iter().map(|n| n.title.as_str()).collect();
    assert_eq!(
        titles,
        ["Alpha", "Beta", "Gamma", "Quiet"],
        "stacks are not nodes"
    );
    assert_eq!(
        g.edges,
        [(0, 1), (0, 2)],
        "Alpha-Beta once although linked both ways and twice; Alpha-Gamma; nothing else"
    );
}
