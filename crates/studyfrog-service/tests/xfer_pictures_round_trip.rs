#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A stack exported as a ZIP and imported into another vault brings its pictures back under `assets/`, and the
//! item's reference to them still resolves (EPIC-093).

use std::fs;
use std::path::{Path, PathBuf};

use studyfrog_service::content::load_item_content;
use studyfrog_service::create::IdSource;
use studyfrog_service::session::open_vault;
use studyfrog_service::xfer_adapters::read_source;
use studyfrog_service::xfer_export::{export_bundle, export_json_zip};
use studyfrog_service::xfer_import::{Policy, apply_import};

const REFERENCE: &str = "![map](assets/map-1a2b3c4d.png)";

fn scratch(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "studyfrog-xfer-pictures-{label}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

fn seed_source(root: &Path, picture: &[u8]) {
    fs::create_dir_all(root.join("french")).unwrap();
    fs::create_dir_all(root.join("assets")).unwrap();
    fs::write(
        root.join("french/_stack.md"),
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: French\n---\n",
    )
    .unwrap();
    fs::write(
        root.join("french/card.md"),
        format!("---\nid: 0000000000000000000000000A\nkind: card\ntitle: Map\n---\n{REFERENCE}\n???\nBonjour\n"),
    )
    .unwrap();
    fs::write(root.join("assets/map-1a2b3c4d.png"), picture).unwrap();
}

#[test]
fn a_stack_export_imported_elsewhere_restores_the_picture_and_its_reference() {
    let base = scratch("round");
    let src = base.join("source");
    let dst = base.join("destination");
    let picture: Vec<u8> = (0..2048_u32).map(|i| (i * 7 % 256) as u8).collect();
    seed_source(&src, &picture);

    let (source, _) = open_vault(src.to_str().unwrap()).unwrap();
    let bundle = export_bundle(&source, Some("french"), false).unwrap();
    let zip = export_json_zip(&bundle, "2026-12-20").unwrap();
    let archive = base.join("french.zip");
    fs::write(&archive, zip).unwrap();
    let (read, _) = read_source(&archive).unwrap();

    fs::create_dir_all(&dst).unwrap();
    let (mut target, _) = open_vault(dst.to_str().unwrap()).unwrap();
    let ids = IdSource {
        now_ms: 1_700_000_000_000,
        random: [9; 10],
    };
    let done = apply_import(&mut target, &read, None, (Policy::Skip, false), ids).unwrap();
    assert_eq!(done.created, 1, "notes={:?}", done.notes);

    let restored = fs::read(dst.join("assets/map-1a2b3c4d.png")).unwrap();
    assert_eq!(restored, picture, "the picture is restored under assets/");
    let uid = studyfrog_store::item_meta::load_item_meta(&target.conn)
        .unwrap()
        .into_keys()
        .next()
        .expect("the card was imported");
    let content = load_item_content(&target, uid).unwrap();
    assert!(
        content.prompt.contains(REFERENCE),
        "the reference resolves to the restored file: {:?}",
        content.prompt
    );
    let _ = fs::remove_dir_all(&base);
}
