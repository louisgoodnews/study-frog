//! What the UI shows about a vault, read from the index (never from the files).

use rusqlite::Connection;
use studyfrog_core::scheduler::Scheduler;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::parse_ulid;

use crate::error::{StoreError, sql_err};
use crate::overview_stacks::stacks;

/// One stack with its item counts and settings.
#[derive(Debug, Clone, PartialEq)]
pub struct StackRow {
    /// Stack identity.
    pub uid: Uid,
    /// Title from `_stack.md`.
    pub title: String,
    /// Vault-relative folder (empty for the vault root).
    pub folder: String,
    /// The folder of the stack this one sits inside, if any.
    pub parent: Option<String>,
    /// The subjects the stack names itself (items and stacks inside it take them when they name none).
    pub subjects: Vec<String>,
    /// Notes in the stack.
    pub notes: usize,
    /// Cards in the stack.
    pub cards: usize,
    /// Questions in the stack.
    pub questions: usize,
    /// The stack's scheduler, `None` for the vault default.
    pub scheduler: Option<Scheduler>,
    /// Daily new-item limit.
    pub daily_new_limit: Option<u32>,
    /// Daily review limit.
    pub daily_review_limit: Option<u32>,
    /// The status the stack states itself; `None` leaves it to its items.
    pub status: Option<studyfrog_core::status::Status>,
    /// The stack's key (`STACK_3`), if it has one.
    pub key: Option<String>,
    /// How the stack's cards are presented; `None` is the default (text first).
    pub presentation: Option<studyfrog_core::presentation::Presentation>,
    /// Whether the opt-in format comparison is on for this deck (STORY-0260). Off unless the user turned it on.
    pub format_comparison: bool,
}

/// A file or settings problem worth showing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Problem {
    /// Vault-relative path (a folder for a `_stack.toml`).
    pub path: String,
    /// What is wrong.
    pub message: String,
}

/// The whole picture.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct VaultOverview {
    /// Stacks in tree order: a stack comes right before the stacks inside it.
    pub stacks: Vec<StackRow>,
    /// Items outside every stack.
    pub inbox_items: usize,
    /// Files that failed to parse and invalid settings files.
    pub problems: Vec<Problem>,
}

/// Each stack's uid and folder, without the item counts: what a lookup by folder needs. The counts of
/// [`load_overview`] scan the item table once per stack, so a per-rating lookup must not use them.
pub fn stack_folders(conn: &Connection) -> Result<Vec<(Uid, String)>, StoreError> {
    let mut stmt = conn
        .prepare("SELECT s.uid, s.folder FROM stack_setting s")
        .map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .map_err(sql_err)?;
    rows.map(|row| {
        let (id, folder) = row.map_err(sql_err)?;
        let uid = parse_ulid(&id).ok_or_else(|| StoreError::Corrupt(format!("ulid: {id:?}")))?;
        Ok((uid, folder))
    })
    .collect()
}

/// The files in the database that have an error recorded, with the path and the error.
fn problems(conn: &Connection) -> Result<Vec<Problem>, StoreError> {
    let sql = "SELECT path, error FROM file WHERE error IS NOT NULL
               UNION ALL SELECT folder, error FROM stack_config WHERE error IS NOT NULL ORDER BY 1";
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| {
            Ok(Problem {
                path: r.get(0)?,
                message: r.get(1)?,
            })
        })
        .map_err(sql_err)?;
    let mut all: Vec<Problem> = rows.collect::<Result<_, _>>().map_err(sql_err)?;
    let refs = crate::refs_index::reference_problems(conn)?;
    all.extend(
        refs.into_iter()
            .map(|(path, message)| Problem { path, message }),
    );
    all.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(all)
}

/// Read the overview from the index.
pub fn load_overview(conn: &Connection) -> Result<VaultOverview, StoreError> {
    let inbox: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM item WHERE stack_path IS NULL AND kind != 'stack'",
            [],
            |r| r.get(0),
        )
        .map_err(sql_err)?;
    Ok(VaultOverview {
        stacks: stacks(conn)?,
        inbox_items: inbox as usize,
        problems: problems(conn)?,
    })
}

pub use crate::items::{
    IndexedItem, ItemRow, due_items, item_path, linking_to, list_items, load_indexed_items,
    recent_items, resolve_title, search_items, status_counts,
};
pub use crate::link_graph::{GraphNode, LinkGraph, load_link_graph};
