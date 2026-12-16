//! Indexed items for queue building, and lookups by path, title or link.

use super::rows::ItemRow;
use crate::error::{StoreError, sql_err};
use crate::item_rows::{ITEM_COLS, item_row, raw_item};
use crate::traits::{inherited, own_of, stack_traits};
use rusqlite::Connection;
use studyfrog_core::event::Difficulty;
use studyfrog_core::priority::Priority;
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::parse_ulid;

/// What queue building needs to know about an indexed item (no file content).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IndexedItem {
    /// Item identity.
    pub uid: Uid,
    /// Note, card or question.
    pub kind: studyfrog_core::plan::ItemKind,
    /// Owning stack, `Uid(0)` for the inbox.
    pub stack: Uid,
    /// The other stacks that reference it.
    pub also_in: Vec<Uid>,
    /// Tags.
    pub tags: Vec<String>,
    /// Position in path order, the base order of sequential runs.
    pub position: u32,
    /// How much it matters: its own, else its stack's, else medium.
    pub priority: Priority,
    /// How hard its owner says it is: its own, else its stack's, if either says.
    pub difficulty: Option<Difficulty>,
    /// Whether the text has cloze gaps (`{{c1::...}}`), for the cloze-only run filter.
    pub cloze: bool,
}

/// Every studiable item (stacks excluded) in path order, with its stack and tags.
pub fn load_indexed_items(conn: &Connection) -> Result<Vec<IndexedItem>, StoreError> {
    let mut tags = crate::item_tags::tags_by_item(conn)?;
    let mut also = crate::refs_index::referencing_stacks(conn)?;
    let stacks = stack_traits(conn)?;
    let sql = "SELECT i.uid, i.kind, s.uid, i.priority, i.difficulty, i.stack_path,
               CASE WHEN i.body LIKE '%{{c%' THEN i.body END
               FROM item i LEFT JOIN stack_setting s ON s.folder = i.stack_path
               WHERE i.kind != 'stack' ORDER BY i.path";
    let mut stmt = conn.prepare(sql).map_err(sql_err)?;
    let rows = stmt
        .query_map([], |r| {
            let text = |i: usize| r.get::<_, Option<String>>(i);
            let kind = r.get::<_, String>(1)?;
            Ok((
                r.get::<_, String>(0)?,
                kind,
                text(2)?,
                (text(3)?, text(4)?, text(5)?),
                text(6)?,
            ))
        })
        .map_err(sql_err)?;
    let mut out = Vec::new();
    for (position, row) in rows.enumerate() {
        let (id, kind, stack, (p, d, folder), body) = row.map_err(sql_err)?;
        let cloze = body.is_some_and(|b| !studyfrog_md::cloze::cloze_groups(&b).is_empty());
        let (priority, difficulty) = inherited(own_of(p, d), folder.as_deref(), &stacks);
        let corrupt = |what: &str, v: &str| StoreError::Corrupt(format!("{what}: {v:?}"));
        out.push(IndexedItem {
            uid: parse_ulid(&id).ok_or_else(|| corrupt("ulid", &id))?,
            kind: studyfrog_core::plan::item_kind_from_name(&kind)
                .ok_or_else(|| corrupt("kind", &kind))?,
            stack: stack.as_deref().map_or(Ok(Uid(0)), |s| {
                parse_ulid(s).ok_or_else(|| corrupt("ulid", s))
            })?,
            also_in: also.remove(&id).unwrap_or_default(),
            tags: tags.remove(&id).unwrap_or_default(),
            position: position as u32,
            priority,
            difficulty,
            cloze,
        });
    }
    Ok(out)
}

/// Vault-relative path of an indexed item, if it is (still) in the index.
pub fn item_path(conn: &Connection, uid: Uid) -> Result<Option<String>, StoreError> {
    let sql = "SELECT path FROM item WHERE uid = ?1";
    match conn.query_row(sql, [studyfrog_md::ulid::format_ulid(uid)], |r| r.get(0)) {
        Ok(path) => Ok(Some(path)),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(sql_err(e)),
    }
}

/// The first non-stack item whose title equals `target`, ignoring case (path order breaks ties).
/// Aliases are not indexed yet, so only titles resolve.
pub fn resolve_title(conn: &Connection, target: &str) -> Result<Option<Uid>, StoreError> {
    let sql = "SELECT uid FROM item WHERE title = ?1 COLLATE NOCASE AND kind != 'stack' ORDER BY path LIMIT 1";
    match conn.query_row(sql, [target.trim()], |r| r.get::<_, String>(0)) {
        Ok(id) => parse_ulid(&id)
            .map(Some)
            .ok_or_else(|| StoreError::Corrupt(format!("ulid: {id:?}"))),
        Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
        Err(e) => Err(sql_err(e)),
    }
}

/// The items (not stacks) whose text links to `title` with a wikilink, without `except` itself.
pub fn linking_to(conn: &Connection, title: &str, except: Uid) -> Result<Vec<ItemRow>, StoreError> {
    let sql = format!(
        "SELECT DISTINCT {ITEM_COLS}
               FROM link l JOIN item i ON i.uid = l.src_uid
               LEFT JOIN mem_primary m ON m.item_uid = i.uid LEFT JOIN sm2_primary s ON s.item_uid = i.uid
               WHERE l.target = ?1 COLLATE NOCASE AND i.kind != 'stack' AND i.uid != ?2
               ORDER BY i.title COLLATE NOCASE, i.path"
    );
    let mut stmt = conn.prepare(&sql).map_err(sql_err)?;
    let params = (title.trim(), studyfrog_md::ulid::format_ulid(except));
    let rows = stmt.query_map(params, raw_item).map_err(sql_err)?;
    rows.map(|r| item_row(r.map_err(sql_err)?)).collect()
}
