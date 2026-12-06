#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Reading a TOML or RON export back in through the source adapters (TASK-0220).

mod xfer_formats_common;

use xfer_formats_common::*;

use std::fs;

use studyfrog_service::xfer_adapters::read_source;
use studyfrog_service::xfer_export::export_bundle;
use studyfrog_service::xfer_ron::to_ron;
use studyfrog_service::xfer_toml::to_toml;

#[test]
fn read_source_supports_toml_and_ron_files() {
    let (_d, s) = source("read-source");
    let bundle = export_bundle(&s, None, false).unwrap();
    let tmp = std::env::temp_dir().join(format!("read-src-{}", std::process::id()));
    let _ = fs::remove_dir_all(&tmp);
    fs::create_dir_all(&tmp).unwrap();

    let toml_path = tmp.join("test.toml");
    let ron_path = tmp.join("test.ron");
    fs::write(&toml_path, to_toml(&bundle, "2026-01-01T00:00:00Z")).unwrap();
    fs::write(&ron_path, to_ron(&bundle, "2026-01-01T00:00:00Z")).unwrap();

    let (from_t, adapter_t) = read_source(&toml_path).unwrap();
    let (from_r, adapter_r) = read_source(&ron_path).unwrap();

    assert_eq!(adapter_t, "StudyFrog export (TOML)");
    assert_eq!(adapter_r, "StudyFrog export (RON)");
    assert_eq!(from_t.items.len(), bundle.items.len());
    assert_eq!(from_r.items.len(), bundle.items.len());

    let _ = fs::remove_dir_all(&tmp);
}
