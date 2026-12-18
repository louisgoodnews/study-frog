use super::*;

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
pub(super) fn names_chosen(target: &str, stack: &str) -> bool {
    stack == target || target.rsplit('/').next() == Some(stack)
}

/// Where an item goes. `None` is "as the file says"; `Some("")` is the vault root (an item with no stack
/// goes there, and its stack, if it names one, is made at the root); `Some(folder)` puts items in that
/// folder, nested by their own stack, unless their stack is the chosen one.
pub(super) fn destination(item: &XItem, target: Option<&str>) -> Result<String, String> {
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

/// The display title of `item`, or the default card title from its text when it has none.
pub(crate) fn label(item: &XItem) -> String {
    if item.title.trim().is_empty() {
        default_card_title(&item.text)
    } else {
        item.title.trim().to_owned()
    }
}

/// An item already in the vault: its path and uid.
pub(crate) type Existing = (Uid, String);

/// The known items of a vault: their paths by id, and their ids by folder and text.
pub(crate) struct Known {
    pub(crate) by_id: HashMap<Uid, String>,
    pub(crate) by_text: HashMap<(String, String, String), Existing>,
}

/// Loads the known items of the vault `session`; fails when the store cannot be read.
pub(crate) fn known(session: &VaultSession) -> Result<Known, ServiceError> {
    let mut k = Known {
        by_id: HashMap::new(),
        by_text: HashMap::new(),
    };
    for (uid, m) in load_item_meta(&session.conn).map_err(ServiceError::Store)? {
        k.by_id.insert(uid, m.path.clone());
        let Some(folder) = m.stack.clone() else {
            continue;
        };
        if let Ok(loaded) = load_document(session, uid) {
            let (a, b) = match &loaded.doc {
                Doc::Card(d) => (d.front.clone(), d.back.clone()),
                Doc::Question(d) => (d.prompt.clone(), d.reference.clone()),
                _ => continue,
            };
            k.by_text.insert(
                (folder, a.trim().to_owned(), b.trim().to_owned()),
                (uid, m.path),
            );
        }
    }
    Ok(k)
}
