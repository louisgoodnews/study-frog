//! SQLite storage of virtual inline cards: the table, and replacing or loading one note's cards.

use rusqlite::{Connection, params};
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::{format_ulid, parse_ulid};

use crate::error::{StoreError, sql_err};
use crate::inline_index::VirtualInlineCard;

/// Ensures the `inline_cards` SQLite table and its parent index exist.
pub fn ensure_inline_cards_table(conn: &Connection) -> Result<(), StoreError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS inline_cards (
            parent_uid  TEXT NOT NULL,
            virtual_uid TEXT PRIMARY KEY,
            term        TEXT NOT NULL,
            definition  TEXT NOT NULL,
            line_number INTEGER NOT NULL
        );
        CREATE INDEX IF NOT EXISTS idx_inline_cards_parent ON inline_cards(parent_uid);",
    )
    .map_err(sql_err)?;
    Ok(())
}

/// Replaces all inline cards for `parent_uid` with the provided slice in a transaction.
pub fn sync_inline_cards(
    conn: &Connection,
    parent_uid: Uid,
    cards: &[VirtualInlineCard],
) -> Result<(), StoreError> {
    ensure_inline_cards_table(conn)?;
    let tx = conn.unchecked_transaction().map_err(sql_err)?;
    let p_str = format_ulid(parent_uid);
    tx.execute("DELETE FROM inline_cards WHERE parent_uid = ?1", [&p_str])
        .map_err(sql_err)?;
    {
        let mut stmt = tx
            .prepare_cached(
                "INSERT OR REPLACE INTO inline_cards (parent_uid, virtual_uid, term, definition, line_number)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
            )
            .map_err(sql_err)?;
        for card in cards {
            let v_str = format_ulid(card.virtual_uid);
            stmt.execute(params![
                &p_str,
                &v_str,
                &card.term,
                &card.definition,
                card.line_number as i64,
            ])
            .map_err(sql_err)?;
        }
    }
    tx.commit().map_err(sql_err)?;
    Ok(())
}

/// Loads all virtual inline cards associated with `parent_uid`, ordered by line number.
pub fn load_inline_cards(
    conn: &Connection,
    parent_uid: Uid,
) -> Result<Vec<VirtualInlineCard>, StoreError> {
    ensure_inline_cards_table(conn)?;
    let p_str = format_ulid(parent_uid);
    let mut stmt = conn
        .prepare(
            "SELECT parent_uid, virtual_uid, term, definition, line_number
             FROM inline_cards
             WHERE parent_uid = ?1
             ORDER BY line_number, virtual_uid",
        )
        .map_err(sql_err)?;

    let rows = stmt
        .query_map([&p_str], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, i64>(4)?,
            ))
        })
        .map_err(sql_err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(sql_err)?;

    let mut out = Vec::with_capacity(rows.len());
    for (p, v, term, definition, line) in rows {
        let parent = parse_ulid(&p)
            .ok_or_else(|| StoreError::Corrupt(format!("invalid parent_uid ULID: {p:?}")))?;
        let virtual_uid = parse_ulid(&v)
            .ok_or_else(|| StoreError::Corrupt(format!("invalid virtual_uid ULID: {v:?}")))?;
        out.push(VirtualInlineCard {
            parent_uid: parent,
            virtual_uid,
            term,
            definition,
            line_number: line as usize,
        });
    }
    Ok(out)
}
