#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! Interchange export formats: JSON, TOML and RON (TASK-0220).

mod xfer_formats_common;

use xfer_formats_common::*;

use studyfrog_core::review::{Rating, Review};
use studyfrog_core::time::UnixMs;
use studyfrog_core::uid::Uid;
use studyfrog_service::xfer_doc::ExportDoc;
use studyfrog_service::xfer_export::export_bundle;
use studyfrog_service::xfer_json::{from_json, to_json};
use studyfrog_service::xfer_ron::{from_ron, to_ron};
use studyfrog_service::xfer_toml::{from_toml, to_toml};
use studyfrog_store::schedule::insert_review;

#[test]
fn plain_export_produces_identical_bundles_across_json_toml_and_ron() {
    let (_d, s) = source("plain");
    let bundle = export_bundle(&s, None, false).unwrap();
    let exported = "2026-01-01T00:00:00Z";

    let json_text = to_json(&bundle, exported);
    let toml_text = to_toml(&bundle, exported);
    let ron_text = to_ron(&bundle, exported);

    // Standard crates can parse them as valid data
    let _: serde_json::Value = serde_json::from_str(&json_text).unwrap();
    let _: toml::Value = toml::from_str(&toml_text).unwrap();
    let _: ron::Value = ron::from_str(&ron_text).unwrap();

    // ExportDoc round trips
    let json_doc: ExportDoc = serde_json::from_str(&json_text).unwrap();
    let toml_doc: ExportDoc = toml::from_str(&toml_text).unwrap();
    let ron_doc: ExportDoc = ron::from_str(&ron_text).unwrap();
    assert_eq!(json_doc, toml_doc);
    assert_eq!(json_doc, ron_doc);

    // From implementations reconstruct identical bundles
    let from_j = from_json(&json_text).unwrap();
    let from_t = from_toml(&toml_text).unwrap();
    let from_r = from_ron(&ron_text).unwrap();

    assert_eq!(from_j.stacks, bundle.stacks);
    assert_eq!(from_j.items, bundle.items);
    assert_eq!(from_j, from_t);
    assert_eq!(from_j, from_r);
}

#[test]
fn advanced_export_includes_references_per_stack_values_averages_and_reviews() {
    let (_d, s) = source("advanced");

    // Add review history
    let r = Review {
        item: Uid(0xA),
        rating: Rating::Good,
        at: UnixMs(1_700_000_000_000),
        elapsed_days: 1.0,
    };
    insert_review(&s.conn, &r).unwrap();

    let bundle = export_bundle(&s, None, true).unwrap();
    let exported = "2026-01-01T00:00:00Z";

    let item = bundle
        .items
        .iter()
        .find(|i| i.id == Some(Uid(0xA)))
        .unwrap();
    assert_eq!(item.also_in, vec!["french/verbs"]);
    assert_eq!(item.reviews.len(), 1);

    let json_text = to_json(&bundle, exported);
    let toml_text = to_toml(&bundle, exported);
    let ron_text = to_ron(&bundle, exported);

    // All contain the advanced scheduling keys
    assert!(json_text.contains("\"reviews\"") && json_text.contains("\"also_in\""));
    assert!(toml_text.contains("reviews") && toml_text.contains("also_in"));
    assert!(ron_text.contains("reviews") && ron_text.contains("also_in"));

    // Standard crates parse without error
    let _: serde_json::Value = serde_json::from_str(&json_text).unwrap();
    let _: toml::Value = toml::from_str(&toml_text).unwrap();
    let _: ron::Value = ron::from_str(&ron_text).unwrap();

    // Reconstruct identical bundles
    let from_j = from_json(&json_text).unwrap();
    let from_t = from_toml(&toml_text).unwrap();
    let from_r = from_ron(&ron_text).unwrap();

    assert_eq!(from_j.items[0].reviews, item.reviews);
    assert_eq!(from_j.items[0].also_in, item.also_in);
    assert_eq!(from_j, from_t);
    assert_eq!(from_j, from_r);
}
