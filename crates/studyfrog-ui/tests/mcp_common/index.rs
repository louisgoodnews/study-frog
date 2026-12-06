//! Snapshots of a vault for the read-only checks: its markdown files, and every row of its index.
use std::collections::BTreeMap;
use std::path::Path;

use studyfrog_ui::mcp_vault::VaultCtx;

pub fn markdown_files(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut files = BTreeMap::new();
    let mut todo = vec![root.to_path_buf()];
    while let Some(dir) = todo.pop() {
        for entry in std::fs::read_dir(&dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                todo.push(path);
            } else if path.extension().is_some_and(|e| e == "md") {
                files.insert(
                    path.strip_prefix(root).unwrap().display().to_string(),
                    std::fs::read(&path).unwrap(),
                );
            }
        }
    }
    files
}

/// Every row of every table of the index, as text: a change anywhere shows.
pub fn index_rows(ctx: &VaultCtx) -> Vec<String> {
    let conn = &ctx.session.conn;
    let mut stmt = conn
        .prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")
        .unwrap();
    let tables: Vec<String> = stmt
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    let mut out = Vec::new();
    for t in tables {
        let mut rows = conn.prepare(&format!("SELECT * FROM \"{t}\"")).unwrap();
        let n = rows.column_count();
        let all: Vec<String> = rows
            .query_map([], |r| {
                let cells: Vec<String> = (0..n)
                    .map(|i| format!("{:?}", r.get::<_, rusqlite::types::Value>(i).unwrap()))
                    .collect();
                Ok(cells.join("|"))
            })
            .unwrap()
            .map(Result::unwrap)
            .collect();
        out.extend(all.into_iter().map(|row| format!("{t}: {row}")));
    }
    out
}
