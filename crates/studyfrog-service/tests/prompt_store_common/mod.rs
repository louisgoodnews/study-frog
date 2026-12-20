#![allow(dead_code)] // each test file uses a part of these helpers

//! Helpers for the saved prompt tests: a temporary folder the test removes, and a saved graph with a blank text.

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use studyfrog_core::prompt_graph::{NodeKind, NodeSource, PromptGraph};
use studyfrog_service::session::ServiceError;

#[path = "../prompt_compile_common/mod.rs"]
mod compile;
#[allow(unused_imports)] // each test binary uses a different subset of these helpers
pub use compile::{blank, edge, graph, no_pick, node};

/// A folder under the system temporary folder, named for the test, removed when the value is dropped.
pub struct TempDir(pub PathBuf);

/// A new temporary folder for `label`, created empty; any earlier folder of that name is removed first.
pub fn temp_dir(label: &str) -> TempDir {
    let dir = std::env::temp_dir().join(format!(
        "studyfrog-prompt-store-{label}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    TempDir(dir)
}

/// The saved prompts folder inside `t` (created on the first save).
pub fn prompts_dir(t: &TempDir) -> PathBuf {
    t.0.join("prompts")
}

impl Drop for TempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

/// The text of the blank action in [`saved`], as the user typed it: its code fence is left open.
pub const OPEN_FENCE: &str = "Write questions.\n\n\n```rust\nlet x = 1;";

/// A graph named `name`: a library trigger for `questions`, then a blank action holding [`OPEN_FENCE`].
pub fn saved(name: &str) -> PromptGraph {
    let mut g = graph(
        vec![
            node(
                "t",
                NodeKind::Trigger,
                NodeSource::Library {
                    id: "questions".to_owned(),
                    picks: BTreeMap::new(),
                },
            ),
            node("a", NodeKind::Action, blank(OPEN_FENCE)),
        ],
        vec![edge("t", 0, "a")],
    );
    g.name = name.to_owned();
    g
}

/// Whether a result is the refusal `Invalid`.
pub fn is_invalid<T>(r: &Result<T, ServiceError>) -> bool {
    matches!(r, Err(ServiceError::Invalid(_)))
}
