//! Saving, loading and deleting chunk embeddings.

use super::types::ChunkEmbedding;
use super::vectors::decode_vector_blob;
use super::vectors::encode_vector_blob;
use crate::error::{StoreError, sql_err};
use rusqlite::{Connection, params};
use studyfrog_core::uid::Uid;
use studyfrog_md::ulid::{format_ulid, parse_ulid};

/// Ensure the `vault_embeddings` SQLite table exists.
pub fn ensure_rag_schema(conn: &Connection) -> Result<(), StoreError> {
    conn.execute_batch(
        "CREATE TABLE IF NOT EXISTS vault_embeddings (
            item_id   TEXT NOT NULL,
            chunk_idx INTEGER NOT NULL,
            text      TEXT NOT NULL,
            vector    BLOB NOT NULL,
            PRIMARY KEY (item_id, chunk_idx)
        );",
    )
    .map_err(sql_err)?;
    Ok(())
}

/// Insert or replace a chunk embedding row for an item.
pub fn insert_chunk_embedding(
    conn: &Connection,
    item_id: &Uid,
    chunk_idx: usize,
    text: &str,
    vector: &[f32],
) -> Result<(), StoreError> {
    ensure_rag_schema(conn)?;
    let id_str = format_ulid(*item_id);
    let blob = encode_vector_blob(vector);
    conn.execute(
        "INSERT OR REPLACE INTO vault_embeddings (item_id, chunk_idx, text, vector)
         VALUES (?1, ?2, ?3, ?4)",
        params![id_str, chunk_idx as i64, text, blob],
    )
    .map_err(sql_err)?;
    Ok(())
}

/// Load all chunk embeddings from the `vault_embeddings` table.
pub fn load_chunk_embeddings(conn: &Connection) -> Result<Vec<ChunkEmbedding>, StoreError> {
    ensure_rag_schema(conn)?;
    let mut stmt = conn
        .prepare_cached(
            "SELECT item_id, chunk_idx, text, vector
             FROM vault_embeddings
             ORDER BY item_id, chunk_idx",
        )
        .map_err(sql_err)?;

    let rows = stmt
        .query_map([], |row| {
            let item_id_str: String = row.get(0)?;
            let chunk_idx: i64 = row.get(1)?;
            let text: String = row.get(2)?;
            let blob: Vec<u8> = row.get(3)?;
            Ok((item_id_str, chunk_idx, text, blob))
        })
        .map_err(sql_err)?;

    let mut embeddings = Vec::new();
    for row in rows {
        let (id_str, chunk_idx, text, blob) = row.map_err(sql_err)?;
        let item_id = parse_ulid(&id_str)
            .ok_or_else(|| StoreError::Corrupt(format!("malformed item_id ulid: {id_str}")))?;
        let vector = decode_vector_blob(&blob)?;
        embeddings.push(ChunkEmbedding {
            item_id,
            chunk_idx: chunk_idx as usize,
            text,
            vector,
        });
    }
    Ok(embeddings)
}

/// Delete all chunk embeddings belonging to a specific item.
pub fn delete_item_embeddings(conn: &Connection, item_id: &Uid) -> Result<(), StoreError> {
    ensure_rag_schema(conn)?;
    let id_str = format_ulid(*item_id);
    conn.execute("DELETE FROM vault_embeddings WHERE item_id = ?1", [&id_str])
        .map_err(sql_err)?;
    Ok(())
}
