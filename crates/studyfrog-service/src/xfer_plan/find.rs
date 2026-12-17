use super::*;

/// The existing item that matches `item` in `folder`: by id first, then by text; notes match by id only.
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

/// The number of stack folders on the paths to `folders` that have no stack file yet.
pub(super) fn missing_stacks(session: &VaultSession, folders: &[String]) -> usize {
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

/// Whether `item` is a question with a single or multiple answer type.
pub(super) fn is_choice_question(item: &XItem) -> bool {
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
