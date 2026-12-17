//! The contrastive drill in the window (STORY-0111, `docs/specs/contrastive-drill.md`): match each prompt to
//! its answer among the shuffled answers, see them side by side with what sets each apart, and keep the
//! distinction. Pure; edits the owned state in place.
mod rest;
pub use rest::*;

use studyfrog_core::uid::Uid;
use studyfrog_service::contrast::{CONTRAST_SIZE, ContrastItem, ContrastSaved, ContrastTarget};

use crate::effect::Effect;
use crate::recall_types::{RecallEffect, RecallMsg};
use crate::recall_ui::{effect, notice};
use crate::state::{NoticeKind, State};

/// A drill on screen.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Contrast {
    /// The items asked for.
    pub uids: Vec<Uid>,
    /// The items, once loaded.
    pub items: Vec<ContrastItem>,
    /// The answer slots: slot `k` shows the answer of item `order[k]`.
    pub order: Vec<usize>,
    /// The slot chosen for each item.
    pub picks: Vec<Option<usize>>,
    /// The matches were checked; the answers show side by side.
    pub checked: bool,
    /// The distinction being written.
    pub distinction: String,
    /// Where it goes.
    pub target: ContrastTarget,
    /// What the last save wrote.
    pub saved: Option<String>,
    /// Why loading or saving failed.
    pub error: Option<String>,
    /// Loading or saving.
    pub busy: bool,
}

/// What to keep.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ContrastSave {
    /// The items.
    pub uids: Vec<Uid>,
    /// The distinction.
    pub text: String,
    /// Hints or a note.
    pub target: ContrastTarget,
}

/// Something happened in the drill.
#[derive(Debug, Clone, PartialEq)]
pub enum ContrastMsg {
    /// Open a drill of these items (2 to 4).
    Open(Vec<Uid>),
    /// The items arrived.
    Loaded(Result<Vec<ContrastItem>, String>),
    /// Item `0` is matched with answer slot `1`.
    Pick(usize, usize),
    /// Check the matches.
    Check,
    /// The distinction was edited.
    Distinction(String),
    /// Where the distinction goes.
    Target(ContrastTarget),
    /// Keep the distinction.
    Save,
    /// It was kept (or not).
    Saved(Result<Box<ContrastSaved>, String>),
    /// Close the drill.
    Close,
}

/// The message for the drill.
pub fn msg(m: ContrastMsg) -> crate::msg::Msg {
    crate::msg::Msg::Recall(RecallMsg::Contrast(m))
}

/// A shuffle of `n` answer slots in which no answer stands under its own prompt.
pub fn shuffled(n: usize, seed: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..n).collect();
    let mut x = seed | 1;
    for i in (1..n).rev() {
        x = x
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        order.swap(i, (x >> 33) as usize % (i + 1));
    }
    if n > 1 && order.iter().enumerate().any(|(k, i)| k == *i) {
        let r = 1 + (seed as usize) % (n - 1);
        order = (0..n).map(|k| (k + r) % n).collect();
    }
    order
}
