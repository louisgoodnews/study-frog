//! The dry run of an import: what would be created, what exists already and what fails. Nothing is written.

use std::collections::HashMap;

use studyfrog_core::plan::ItemKind;
use studyfrog_core::uid::Uid;
use studyfrog_md::doc::Doc;
use studyfrog_store::item_meta::load_item_meta;
use studyfrog_store::stackmap::STACK_FILE;

use crate::create::default_card_title;
use crate::document::load_document;
use crate::session::{ServiceError, VaultSession};
use crate::xfer_model::{Bundle, XItem, safe_folder};

/// Most items one import may write.
pub const MAX_ITEMS: usize = 20_000;

/// What to do with an item that already exists.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Policy {
    /// Leave the existing one.
    Skip,
    /// Overwrite the existing one, keeping its path and id.
    Replace,
    /// Write the new one beside it with a new id.
    KeepBoth,
}

/// What a dry run says about one item.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Verdict {
    /// It would be written.
    Create,
    /// It exists already, at this path.
    Duplicate(String),
    /// It cannot be written, and why.
    Error(String),
}

/// One item of the plan.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PlanLine {
    /// The item's title (or the start of its text).
    pub title: String,
    /// The folder it would go into.
    pub folder: String,
    /// What would happen.
    pub verdict: Verdict,
}

/// The dry run.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ImportPlan {
    /// One line per item, in order.
    pub lines: Vec<PlanLine>,
    /// Stacks that would be created.
    pub new_stacks: usize,
    /// What the reader said about the file.
    pub warnings: Vec<String>,
}

/// How many items the plan would create, find already there, and refuse.
pub fn counts(plan: &ImportPlan) -> (usize, usize, usize) {
    let n = |f: fn(&Verdict) -> bool| plan.lines.iter().filter(|l| f(&l.verdict)).count();
    (
        n(|v| matches!(v, Verdict::Create)),
        n(|v| matches!(v, Verdict::Duplicate(_))),
        n(|v| matches!(v, Verdict::Error(_))),
    )
}

/// Whether an item's stack names the chosen stack itself, by its whole path or its last part. Such an
/// item goes into the chosen stack; a copy of that stack is not nested under it (BUG-0037).
fn names_chosen(target: &str, stack: &str) -> bool {
    stack == target || target.rsplit('/').next() == Some(stack)
}

/// Where an item goes. `None` is "as the file says"; `Some("")` is the vault root (an item with no stack
/// goes there, and its stack, if it names one, is made at the root); `Some(folder)` puts items in that
/// folder, nested by their own stack, unless their stack is the chosen one.
fn destination(item: &XItem, target: Option<&str>) -> Result<String, String> {
    let folder = match (target, item.stack.trim()) {
        (Some(""), s) => s.to_owned(),
        (Some(t), "") => t.to_owned(),
        (Some(t), s) if names_chosen(t, s) => t.to_owned(),
        (Some(t), s) => format!("{t}/{s}"),
        (None, "") => return Err("it names no stack; choose one to import into".to_owned()),
        (None, s) => s.to_owned(),
    };
    if folder.is_empty() || safe_folder(&folder) {
        Ok(folder)
    } else {
        Err(format!("\"{folder}\" is not a usable stack folder"))
    }
}

/// The label for an import item: its title, or its default card title taken from the text.
pub(crate) fn label(item: &XItem) -> String {
    if item.title.trim().is_empty() {
        default_card_title(&item.text)
    } else {
        item.title.trim().to_owned()
    }
}

/// An item already in the vault: its path and uid.
pub(crate) type Existing = (Uid, String);

mod known_items;
pub use known_items::*;
