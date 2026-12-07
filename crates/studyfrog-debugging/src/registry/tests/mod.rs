use std::collections::BTreeMap;

use crate::registry::{Provider, Registry, register, snapshot_all};

fn cache() -> BTreeMap<String, String> {
    BTreeMap::from([("entries".to_string(), "3".to_string())])
}

fn queue() -> BTreeMap<String, String> {
    BTreeMap::from([("depth".to_string(), "0".to_string())])
}

#[test]
fn an_empty_registry_has_no_snapshots() {
    assert!(snapshot_all(&Registry::default()).is_empty());
}

#[test]
fn snapshots_follow_registration_order() {
    let registry = register(
        Registry::default(),
        Provider {
            name: "cache",
            read: cache,
        },
    );
    let registry = register(
        registry,
        Provider {
            name: "queue",
            read: queue,
        },
    );
    let names: Vec<String> = snapshot_all(&registry)
        .into_iter()
        .map(|s| s.name)
        .collect();
    assert_eq!(names, vec!["cache", "queue"]);
}

#[test]
fn a_snapshot_carries_the_provider_data() {
    let registry = register(
        Registry::default(),
        Provider {
            name: "cache",
            read: cache,
        },
    );
    let snapshot = &snapshot_all(&registry)[0];
    assert_eq!(
        snapshot.fields.get("entries").map(String::as_str),
        Some("3")
    );
}
