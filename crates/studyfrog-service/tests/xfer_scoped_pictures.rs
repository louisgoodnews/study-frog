#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! A stack's export carries the pictures its items reference, even when they live in `assets/` (EPIC-093).

use std::fs;

use studyfrog_service::session::open_vault;
use studyfrog_service::xfer_export::export_bundle;

#[test]
fn stack_export_carries_the_pictures_its_items_reference() {
    let dir = std::env::temp_dir().join(format!("studyfrog-scoped-pics-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("french")).unwrap();
    fs::create_dir_all(dir.join("assets")).unwrap();
    fs::write(
        dir.join("french/_stack.md"),
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: French\n---\n",
    )
    .unwrap();
    fs::write(
        dir.join("french/card.md"),
        "---\nid: 0000000000000000000000000A\nkind: card\ntitle: Map\n---\n![map](assets/map-1a2b3c4d.png)\n???\nBonjour\n",
    )
    .unwrap();
    fs::write(dir.join("assets/map-1a2b3c4d.png"), b"PNGDATA").unwrap();
    let (s, _) = open_vault(dir.to_str().unwrap()).unwrap();

    let bundle = export_bundle(&s, Some("french"), false).unwrap();
    let picture = bundle
        .files
        .iter()
        .find(|(p, _)| p == "assets/map-1a2b3c4d.png");
    assert_eq!(picture.map(|(_, d)| d.as_slice()), Some(&b"PNGDATA"[..]));
    let _ = fs::remove_dir_all(&dir);
}
