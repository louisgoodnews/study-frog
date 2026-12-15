//! The read-aloud engine makes no network call (STORY-0272, DEC-0014). This is a static check: the crate's manifest
//! names no networking crate, and no source file opens a socket or names an HTTP client. The runtime is run with a
//! fixed argument list and a local model folder; no URL is passed to it. Run inside a network-disabled sandbox, the
//! ignored real-runtime test in `tests/real_runtime.rs` gives the runtime path check.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fs;
use std::path::PathBuf;

const NETWORK_NAMES: [&str; 9] = [
    "reqwest",
    "ureq",
    "hyper",
    "isahc",
    "surf",
    "std::net",
    "TcpStream",
    "UdpSocket",
    "http://",
];

/// The crate folder, read at run time so a test binary built in another checkout finds this one.
fn crate_dir() -> PathBuf {
    PathBuf::from(
        std::env::var("CARGO_MANIFEST_DIR")
            .unwrap_or_else(|_| env!("CARGO_MANIFEST_DIR").to_owned()),
    )
}

#[test]
fn the_manifest_has_no_networking_dependency() {
    let manifest = fs::read_to_string(crate_dir().join("Cargo.toml")).unwrap();
    let deps = manifest.split("[dev-dependencies]").next().unwrap();
    for name in ["reqwest", "ureq", "hyper", "isahc", "surf"] {
        assert!(
            !deps.contains(name),
            "the speech engine must not depend on {name}"
        );
    }
}

#[test]
fn no_source_file_opens_a_socket_or_names_a_url() {
    for entry in fs::read_dir(crate_dir().join("src")).unwrap() {
        let path = entry.unwrap().path();
        if path.extension().is_none_or(|e| e != "rs") {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap();
        for name in NETWORK_NAMES {
            assert!(!text.contains(name), "{} names {name}", path.display());
        }
    }
}
