//! Turning a diary row into an entry, with the runs it links to.

use crate::diary::{StoredDiaryEntry, ratings_from_json};
use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, Row};
use studyfrog_core::civil::{Date, parse_date};
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::{format_ulid, parse_ulid};

/// Read one diary row into a [`StoredDiaryEntry`], without its links.
pub(super) fn row_to_entry(row: &Row) -> Result<StoredDiaryEntry, rusqlite::Error> {
    let uid_str: String = row.get(0)?;
    let path: String = row.get(1)?;
    let date_str: String = row.get(2)?;
    let title: String = row.get(3)?;
    let study_minutes: Option<u32> = row.get(4)?;
    let ratings_json: String = row.get(5)?;
    let content: String = row.get(6)?;
    let mtime: i64 = row.get(7)?;

    let uid = parse_ulid(&uid_str).unwrap_or(Uid(0));
    let date = parse_date(&date_str).unwrap_or(Date {
        year: 1970,
        month: 1,
        day: 1,
    });
    let ratings = ratings_from_json(&ratings_json);

    Ok(StoredDiaryEntry {
        uid,
        path,
        date,
        title,
        study_minutes,
        ratings,
        content,
        mtime,
        runs: Vec::new(),
        stacks: Vec::new(),
        items: Vec::new(),
        exams: Vec::new(),
        tags: Vec::new(),
    })
}

/// Fill in the runs that one diary entry links to.
pub(super) fn load_entry_links(
    conn: &Connection,
    entry: &mut StoredDiaryEntry,
) -> Result<(), StoreError> {
    let uid = format_ulid(entry.uid);

    let mut stmt = conn
        .prepare_cached("SELECT run_uid FROM diary_runs WHERE diary_uid = ?1 ORDER BY run_uid")
        .map_err(sql_err)?;
    let runs = stmt
        .query_map([&uid], |row| row.get::<_, String>(0))
        .map_err(sql_err)?
        .filter_map(|r| r.ok().and_then(|u| parse_ulid(&u)))
        .collect();
    entry.runs = runs;

    let mut stmt = conn
        .prepare_cached(
            "SELECT stack_ref FROM diary_stacks WHERE diary_uid = ?1 ORDER BY stack_ref",
        )
        .map_err(sql_err)?;
    let stacks = stmt
        .query_map([&uid], |row| row.get::<_, String>(0))
        .map_err(sql_err)?
        .filter_map(Result::ok)
        .collect();
    entry.stacks = stacks;

    let mut stmt = conn
        .prepare_cached("SELECT item_uid FROM diary_items WHERE diary_uid = ?1 ORDER BY item_uid")
        .map_err(sql_err)?;
    let items = stmt
        .query_map([&uid], |row| row.get::<_, String>(0))
        .map_err(sql_err)?
        .filter_map(|r| r.ok().and_then(|u| parse_ulid(&u)))
        .collect();
    entry.items = items;

    let mut stmt = conn
        .prepare_cached("SELECT exam_id FROM diary_exams WHERE diary_uid = ?1 ORDER BY exam_id")
        .map_err(sql_err)?;
    let exams = stmt
        .query_map([&uid], |row| row.get::<_, String>(0))
        .map_err(sql_err)?
        .filter_map(Result::ok)
        .collect();
    entry.exams = exams;

    let mut stmt = conn
        .prepare_cached("SELECT tag FROM diary_tags WHERE diary_uid = ?1 ORDER BY tag")
        .map_err(sql_err)?;
    let tags = stmt
        .query_map([&uid], |row| row.get::<_, String>(0))
        .map_err(sql_err)?
        .filter_map(Result::ok)
        .collect();
    entry.tags = tags;

    Ok(())
}
