use super::*;

/// Opens the Anki collection database from the export files, returning it with its temporary path.
fn open_collection(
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

/// Reads the models, decks and notes of an Anki collection into a bundle.
fn read_collection(conn: &Connection, files: &[(String, Vec<u8>)]) -> Result<Bundle, String> {
    let (models_raw, decks_raw): (String, String) = conn
        .query_row("SELECT models, decks FROM col LIMIT 1", [], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .map_err(|e| format!("the Anki collection is damaged: {e}"))?;
    let (models, decks) = (json_map(&models_raw), json_map(&decks_raw));
    let mut b = Bundle {
        scheduling: true,
        ..Bundle::default()
    };
    let media = media_map(files, &mut b);
    let (notes, deck_of, note_of, log) = rows(conn)?;
    if notes.len() > MAX_ITEMS {
        return Err(format!(
            "the package holds {} notes; one import is limited to {MAX_ITEMS}",
            notes.len()
        ));
    }
    let mut by_note: HashMap<i64, Vec<usize>> = HashMap::new();
    for (nid, mid, tags, flds) in &notes {
        let is_cloze = models
            .get(&mid.to_string())
            .and_then(|m| m.get("type"))
            .and_then(Value::as_i64)
            == Some(1);
        let fields: Vec<String> = flds
            .split('\u{1f}')
            .map(|f| html_to_text(f, &media))
            .collect();
        let deck = deck_of
            .get(nid)
            .and_then(|d| decks.get(&d.to_string()))
            .and_then(|d| d.get("name"))
            .and_then(Value::as_str)
            .unwrap_or("Anki");
        let folder = deck_folder(deck);
        if !b.stacks.iter().any(|s| s.folder == folder) {
            b.stacks.push(XStack {
                folder: folder.clone(),
                title: folder.rsplit('/').next().unwrap_or(&folder).to_owned(),
                description: String::new(),
            });
        }
        let tag_list: Vec<String> = tags.split_whitespace().map(str::to_owned).collect();
        let first = fields.first().cloned().unwrap_or_default();
        let made: Vec<_> = if is_cloze {
            numbers(&first)
                .into_iter()
                .map(|n| {
                    item(
                        ItemKind::Card,
                        &folder,
                        &cloze(&first, Some(n)),
                        &cloze(&first, None),
                    )
                })
                .collect()
        } else {
            vec![item(
                ItemKind::Card,
                &folder,
                &first,
                fields.get(1).map_or("", String::as_str),
            )]
        };
        for mut it in made {
            it.tags = tag_list.clone();
            by_note.entry(*nid).or_default().push(b.items.len());
            b.items.push(it);
        }
    }
    let mut last: HashMap<i64, i64> = HashMap::new();
    for (at, cid, ease) in log {
        let (Some(nid), Some(rating)) = (
            note_of.get(&cid),
            rating_from_value(ease.clamp(0, 255) as u8),
        ) else {
            continue;
        };
        let Some(&first_item) = by_note.get(nid).and_then(|v| v.first()) else {
            continue;
        };
        let days = last
            .insert(cid, at)
            .map_or(0.0, |p| ((at - p) as f32 / 86_400_000.0).floor());
        b.items[first_item].reviews.push(XReview {
            at_ms: at,
            rating,
            elapsed_days: days,
        });
    }
    if b.items.is_empty() {
        b.warnings.push("the package holds no notes".to_owned());
    }
    Ok(b)
}
