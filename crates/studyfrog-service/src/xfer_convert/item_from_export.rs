use super::*;

/// Turns the exported form of item `n` into an item; fails when its kind or id is not valid.
pub(super) fn item_from_export(n: usize, i: ExportItem) -> Result<XItem, String> {
    let kind = item_kind_from_name(&i.kind)
        .ok_or_else(|| format!("item {}: the kind must be note, card or question", n + 1))?;
    let id = match i.id.as_deref() {
        Some(s) => {
            Some(parse_ulid(s).ok_or_else(|| format!("item {}: \"{s}\" is not an id", n + 1))?)
        }
        None => None,
    };
    let reviews = i
        .reviews
        .into_iter()
        .filter_map(|r| {
            rating_from_word(&r.rating).map(|rating| XReview {
                at_ms: r.at,
                rating,
                elapsed_days: r.elapsed_days,
            })
        })
        .collect();
    let stacks = i
        .stacks
        .into_iter()
        .map(|s| XStackMemory {
            stack: s.stack,
            source: s.source,
            difficulty: s.difficulty,
            familiarity: s.familiarity,
            due: s.due,
        })
        .collect();
    let average = i.average.map(|a| XAverage {
        familiarity: a.familiarity,
        difficulty: a.difficulty,
    });

    let mut extra = Vec::new();
    if let Some(at) = i.answer_type.filter(|s| !s.trim().is_empty()) {
        extra.push(("answer_type".to_owned(), at));
    }

    Ok(XItem {
        id,
        kind,
        title: i.title,
        text: i.text,
        answer: i.answer,
        tags: i.tags,
        stack: i.stack,
        also_in: i.also_in,
        status: i.status,
        priority: i.priority,
        difficulty: i.difficulty,
        reviews,
        stacks,
        average,
        extra,
    })
}

/// Reconstruct a `Bundle` from an `ExportDoc`.
pub fn bundle_from_export_doc(doc: ExportDoc) -> Result<Bundle, String> {
    if doc.format != FORMAT {
        return Err(
            "this is not a StudyFrog export (its \"format\" is missing or different)".to_owned(),
        );
    }
    if doc.version != VERSION {
        return Err(format!(
            "this export has version {}; this app reads version {VERSION}",
            doc.version
        ));
    }

    let stacks = doc
        .stacks
        .into_iter()
        .map(|s| XStack {
            folder: s.folder,
            title: s.title,
            description: s.description,
        })
        .collect();

    let mut items = Vec::new();
    for (n, i) in doc.items.into_iter().enumerate() {
        items.push(item_from_export(n, i)?);
    }

    Ok(Bundle {
        stacks,
        items,
        scheduling: doc.scheduling,
        ..Bundle::default()
    })
}
