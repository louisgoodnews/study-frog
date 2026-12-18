use super::*;

/// The picture and PDF extensions exported with a deck.
pub(super) const FILE_EXTS: [&str; 5] = ["png", "jpg", "jpeg", "gif", "pdf"];

/// The most files one export collects.
pub(super) const MAX_FILES: usize = 2_000;

/// The scheduling data of an item: its reviews, its memory per stack and its average.
pub(super) type SchedData<'a> = (&'a [XReview], Vec<XStackMemory>, Option<XAverage>);

/// Whether `folder` is inside the export `scope`; no scope means every folder.
pub(super) fn in_scope(folder: &str, scope: Option<&str>) -> bool {
    scope.is_none_or(|s| folder == s || folder.starts_with(&format!("{s}/")))
}

/// The bundle item of a document in `stack`, with its scheduling data when `scheduling` is given.
pub(super) fn item_of(
    doc: &Doc,
    (stack, also_in): (&str, Vec<String>),
    scheduling: Option<SchedData<'_>>,
) -> XItem {
    let m = doc_meta(doc);
    let (kind, text, answer) = match doc {
        Doc::Card(d) => (ItemKind::Card, d.front.clone(), d.back.clone()),
        Doc::Question(d) => (ItemKind::Question, d.prompt.clone(), d.reference.clone()),
        Doc::Note(d) => (ItemKind::Note, d.body.clone(), String::new()),
        Doc::Stack(d) => (ItemKind::Note, d.body.clone(), String::new()),
        Doc::Diary(d) => (ItemKind::Note, d.body.clone(), String::new()),
    };
    let (reviews, stacks, average) = match scheduling {
        Some((r, s, a)) => (r.to_vec(), s, a),
        None => (Vec::new(), Vec::new(), None),
    };
    let mut extra = Vec::new();
    for key in ["answer_type", "color", "source"] {
        if let Some(val) = extra_value(doc, key) {
            extra.push((key.to_owned(), val));
        }
    }
    XItem {
        id: Some(m.uid),
        kind,
        title: m.title.clone(),
        text,
        answer,
        tags: m.tags.clone(),
        stack: stack.to_owned(),
        also_in,
        status: extra_value(doc, "status"),
        priority: extra_value(doc, "priority"),
        difficulty: extra_value(doc, "difficulty"),
        reviews,
        stacks,
        average,
        extra,
    }
}

/// Collects the picture and PDF files under `dir` into `out`, with paths relative to `root`, up to `MAX_FILES`.
pub(super) fn files_under(root: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
    let Ok(read) = fs::read_dir(dir) else { return };
    for entry in read.flatten() {
        let path = entry.path();
        if out.len() >= MAX_FILES || entry.file_name().to_string_lossy().starts_with('.') {
            continue;
        }
        if path.is_dir() {
            files_under(root, &path, out);
        } else if path
            .extension()
            .and_then(|e| e.to_str())
            .is_some_and(|e| FILE_EXTS.contains(&e.to_lowercase().as_str()))
        {
            let rel = path
                .strip_prefix(root)
                .map(|p| p.to_string_lossy().replace('\\', "/"));
            if let (Ok(rel), Ok(bytes)) = (rel, fs::read(&path)) {
                out.push((rel, bytes));
            }
        }
    }
}
