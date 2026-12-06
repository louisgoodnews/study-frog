#![allow(clippy::unwrap_used, clippy::expect_used)]
//! SQLite embeddings table: insert, replace, load and delete chunk vectors (TASK-0275).

use studyfrog_core::uid::Uid;
use studyfrog_store::db::open_memory;
use studyfrog_store::rag_store::{
    delete_item_embeddings, ensure_rag_schema, insert_chunk_embedding, load_chunk_embeddings,
};

#[test]
fn test_sqlite_embeddings_insert_and_load() {
    let conn = open_memory().unwrap();
    ensure_rag_schema(&conn).unwrap();
    // Idempotent schema call
    ensure_rag_schema(&conn).unwrap();

    let item1 = Uid(1001);
    let item2 = Uid(1002);

    let v1 = vec![0.1, 0.2, 0.3];
    let v2 = vec![0.4, 0.5, 0.6];
    let v3 = vec![0.7, 0.8, 0.9];

    insert_chunk_embedding(&conn, &item1, 0, "Item 1 Chunk 0", &v1).unwrap();
    insert_chunk_embedding(&conn, &item1, 1, "Item 1 Chunk 1", &v2).unwrap();
    insert_chunk_embedding(&conn, &item2, 0, "Item 2 Chunk 0", &v3).unwrap();

    let all = load_chunk_embeddings(&conn).unwrap();
    assert_eq!(all.len(), 3);
    assert_eq!(all[0].item_id, item1);
    assert_eq!(all[0].chunk_idx, 0);
    assert_eq!(all[0].text, "Item 1 Chunk 0");
    assert_eq!(all[0].vector, v1);

    assert_eq!(all[1].item_id, item1);
    assert_eq!(all[1].chunk_idx, 1);
    assert_eq!(all[1].text, "Item 1 Chunk 1");
    assert_eq!(all[1].vector, v2);

    assert_eq!(all[2].item_id, item2);
    assert_eq!(all[2].chunk_idx, 0);
    assert_eq!(all[2].text, "Item 2 Chunk 0");
    assert_eq!(all[2].vector, v3);
}

#[test]
fn test_sqlite_embeddings_replace_and_delete() {
    let conn = open_memory().unwrap();
    ensure_rag_schema(&conn).unwrap();

    let item1 = Uid(1001);
    let item2 = Uid(1002);
    let v1 = vec![0.1, 0.2, 0.3];
    let v2 = vec![0.7, 0.8, 0.9];

    insert_chunk_embedding(&conn, &item1, 0, "Item 1 Chunk 0", &v1).unwrap();
    insert_chunk_embedding(&conn, &item2, 0, "Item 2 Chunk 0", &v2).unwrap();

    // Replace chunk
    let v1_updated = vec![0.9, 0.8, 0.7];
    insert_chunk_embedding(&conn, &item1, 0, "Item 1 Chunk 0 Updated", &v1_updated).unwrap();
    let updated_all = load_chunk_embeddings(&conn).unwrap();
    assert_eq!(updated_all.len(), 2);
    assert_eq!(updated_all[0].text, "Item 1 Chunk 0 Updated");
    assert_eq!(updated_all[0].vector, v1_updated);

    // Delete item1 embeddings
    delete_item_embeddings(&conn, &item1).unwrap();
    let remaining = load_chunk_embeddings(&conn).unwrap();
    assert_eq!(remaining.len(), 1);
    assert_eq!(remaining[0].item_id, item2);
    assert_eq!(remaining[0].chunk_idx, 0);
}
