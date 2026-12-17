use super::*;

/// The vault folder for pictures imported from Anki.
pub(super) const MEDIA_DIR: &str = "images/anki";

/// Parses a JSON object from an Anki collection column; invalid JSON gives an empty map.
pub(super) fn json_map(raw: &str) -> HashMap<String, Value> {
    serde_json::from_str::<serde_json::Map<String, Value>>(raw)
        .map(|m| m.into_iter().collect())
        .unwrap_or_default()
}

/// The vault folder of an Anki deck name: its `::` parts become nested folders.
pub(super) fn deck_folder(name: &str) -> String {
    let parts: Vec<String> = name
        .split("::")
        .map(|p| {
            p.trim()
                .replace(['/', '\\'], "-")
                .trim_start_matches('.')
                .to_owned()
        })
        .filter(|p| !p.is_empty())
        .collect();
    let folder = parts.join("/");
    if safe_folder(&folder) {
        folder
    } else {
        "Anki".to_owned()
    }
}

/// Copies the media files of an Anki package into `b` and maps each original name, lowercased, to its vault path.
pub(super) fn media_map(files: &[(String, Vec<u8>)], b: &mut Bundle) -> HashMap<String, String> {
    let names = files
        .iter()
        .find(|(p, _)| p == "media")
        .and_then(|(_, d)| serde_json::from_slice::<serde_json::Map<String, Value>>(d).ok())
        .unwrap_or_default();
    let mut map = HashMap::new();
    for (num, name) in names {
        let (Some(name), Some((_, data))) = (name.as_str(), files.iter().find(|(p, _)| *p == num))
        else {
            continue;
        };
        let clean = name.replace(['/', '\\'], "-");
        if clean.starts_with('.') || !clean.contains('.') {
            continue;
        }
        let path = format!("{MEDIA_DIR}/{clean}");
        b.files.push((path.clone(), data.clone()));
        map.insert(name.to_lowercase(), path);
    }
    map
}

/// Writes the Anki collection in `files` to a temporary SQLite file and opens it read-only; returns the connection and the file path.
pub(super) fn open_collection(
    files: &[(String, Vec<u8>)],
) -> Result<(Connection, std::path::PathBuf), String> {
    let (_, data) = files.iter().find(|(p, _)| p == "collection.anki2" || p == "collection.anki21").ok_or("this is not an Anki package: it has no collection.anki2 (export from Anki with the legacy format, \"Support older Anki versions\")")?;
    // A counter keeps two readers in one process (tests, or two imports) from sharing a file.
    static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = std::env::temp_dir().join(format!(
        "studyfrog-anki-{}-{n}-{}.sqlite",
        std::process::id(),
        data.len()
    ));
    fs::write(&path, data).map_err(|e| e.to_string())?;
    let conn = Connection::open_with_flags(&path, OpenFlags::SQLITE_OPEN_READ_ONLY)
        .map_err(|e| format!("the Anki collection cannot be opened: {e}"))?;
    Ok((conn, path))
}

/// Read an `.apkg` file.
pub fn from_apkg(bytes: &[u8]) -> Result<Bundle, String> {
    let files = read_zip(bytes)?;
    let (conn, path) = open_collection(&files)?;
    let result = read_collection(&conn, &files);
    drop(conn);
    let _ = fs::remove_file(path);
    result
}
