use super::*;

/// What is already in the vault, by id and by text, for matching items during an import.
pub(crate) struct Known {
    pub(crate) by_id: HashMap<Uid, String>,
    pub(crate) by_text: HashMap<(String, String, String), Existing>,
}

/// Reads what is already in the vault, by id and by text, for matching during an import.
pub(crate) fn known(session: &VaultSession) -> Result<Known, ServiceError> {
    let mut k = Known {
        by_id: HashMap::new(),
        by_text: HashMap::new(),
    };
    for (uid, m) in load_item_meta(&session.conn).map_err(ServiceError::Store)? {
        k.by_id.insert(uid, m.path.clone());
        let Some(folder) = m.stack.clone() else {
            continue;
        };
        if let Ok(loaded) = load_document(session, uid) {
            let (a, b) = match &loaded.doc {
                Doc::Card(d) => (d.front.clone(), d.back.clone()),
                Doc::Question(d) => (d.prompt.clone(), d.reference.clone()),
                _ => continue,
            };
            k.by_text.insert(
                (folder, a.trim().to_owned(), b.trim().to_owned()),
                (uid, m.path),
            );
        }
    }
    Ok(k)
}

/// The existing vault item that an import item matches, by its id or its text.
pub(crate) fn find(k: &Known, item: &XItem, folder: &str) -> Option<Existing> {
    if let Some(path) = item
        .id
        .and_then(|id| k.by_id.get(&id).map(|p| (id, p.clone())))
    {
        return Some(path);
    }
    (item.kind != ItemKind::Note)
        .then(|| {
            k.by_text
                .get(&(
                    folder.to_owned(),
                    item.text.trim().to_owned(),
                    item.answer.trim().to_owned(),
                ))
                .cloned()
        })
        .flatten()
}

/// The number of folders that have no stack in the vault yet.
fn missing_stacks(session: &VaultSession, folders: &[String]) -> usize {
    let mut seen: Vec<String> = Vec::new();
    for f in folders {
        let mut upto = String::new();
        for part in f.split('/') {
            upto = if upto.is_empty() {
                part.to_owned()
            } else {
                format!("{upto}/{part}")
            };
            if !session.root.join(&upto).join(STACK_FILE).is_file() && !seen.contains(&upto) {
                seen.push(upto.clone());
            }
        }
    }
    seen.len()
}

/// True when an import item is a question with choices.
fn is_choice_question(item: &XItem) -> bool {
    item.kind == ItemKind::Question
        && item.extra.iter().any(|(k, v)| {
            k == "answer_type"
                && (v.eq_ignore_ascii_case("single") || v.eq_ignore_ascii_case("multiple"))
        })
}

/// The dry run: what the import would create, what exists already and what fails. Nothing is written.
pub fn plan_import(
    session: &VaultSession,
    b: &Bundle,
    target: Option<&str>,
) -> Result<ImportPlan, ServiceError> {
    let k = known(session)?;
    let mut plan = ImportPlan {
        warnings: b.warnings.clone(),
        ..ImportPlan::default()
    };
    let mut folders = Vec::new();
    if b.items.len() > MAX_ITEMS {
        return Err(ServiceError::Invalid(format!(
            "the file holds {} items; one import is limited to {MAX_ITEMS}",
            b.items.len()
        )));
    }
    for item in &b.items {
        let (folder, verdict) = match destination(item, target) {
            Err(e) => (String::new(), Verdict::Error(e)),
            Ok(f) if crate::create::check_title(&label(item)).is_err() => (
                f,
                Verdict::Error("its title must be one line without control characters".to_owned()),
            ),
            Ok(f) if item.text.trim().is_empty() => {
                (f, Verdict::Error("it has no text".to_owned()))
            }
            Ok(f)
                if item.kind != ItemKind::Note
                    && !is_choice_question(item)
                    && item.answer.trim().is_empty() =>
            {
                (f, Verdict::Error("it has no back".to_owned()))
            }
            Ok(f) => {
                folders.push(f.clone());
                let v = find(&k, item, &f).map_or(Verdict::Create, |(_, p)| Verdict::Duplicate(p));
                (f, v)
            }
        };
        plan.lines.push(PlanLine {
            title: label(item),
            folder,
            verdict,
        });
    }
    plan.new_stacks = missing_stacks(session, &folders);
    Ok(plan)
}
