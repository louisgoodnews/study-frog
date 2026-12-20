use super::*;

/// The bundle of the whole library (`scope` `None`) or of the stack at `scope` with the stacks inside it.
pub fn export_bundle(
    session: &VaultSession,
    scope: Option<&str>,
    scheduling: bool,
) -> Result<Bundle, ServiceError> {
    let store = ServiceError::Store;
    let mut b = Bundle {
        scheduling,
        ..Bundle::default()
    };
    let overview = load_overview(&session.conn).map_err(store)?;
    for s in overview
        .stacks
        .iter()
        .filter(|s| in_scope(&s.folder, scope))
    {
        let description = match load_document(session, s.uid)?.doc {
            Doc::Stack(d) if d.description.trim().is_empty() => d.body.trim().to_owned(),
            Doc::Stack(d) => d.description,
            _ => String::new(),
        };
        b.stacks.push(XStack {
            folder: s.folder.clone(),
            title: s.title.clone(),
            description,
        });
    }
    let per_stack = if scheduling {
        let now = studyfrog_core::time::UnixMs(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_millis() as i64),
        );
        let scores = crate::fam_refs::reference_scores(&session.conn, now).unwrap_or_default();
        crate::fam_refs::views_by_item(&scores, &overview.stacks)
    } else {
        std::collections::HashMap::new()
    };
    let mut metas: Vec<_> = load_item_meta(&session.conn)
        .map_err(ServiceError::Store)?
        .into_iter()
        .collect();
    metas.sort_by(|a, b| a.1.path.cmp(&b.1.path));
    for (uid, m) in metas {
        let Some(folder) = m.stack.as_deref().filter(|f| in_scope(f, scope)) else {
            continue;
        };
        let also_in: Vec<String> = m
            .also_in
            .iter()
            .filter(|f| in_scope(f, scope))
            .cloned()
            .collect();
        let sched = scheduling.then(|| {
            let revs: Vec<XReview> = load_reviews(&session.conn, uid)
                .unwrap_or_default()
                .iter()
                .map(|r| XReview {
                    at_ms: r.at.0,
                    rating: r.rating,
                    elapsed_days: r.elapsed_days,
                })
                .collect();
            let (mems, avg) = match per_stack.get(&uid) {
                Some(v_list) => {
                    let (fam, diff) = crate::fam_refs::overall(v_list);
                    let avg = (fam.is_some() || diff.is_some()).then_some(XAverage {
                        familiarity: fam,
                        difficulty: diff,
                    });
                    let mems = v_list
                        .iter()
                        .map(|v| XStackMemory {
                            stack: v.folder.clone().unwrap_or_else(|| "Inbox".to_owned()),
                            source: if v.primary {
                                "own".into()
                            } else {
                                "referenced".into()
                            },
                            difficulty: v.difficulty,
                            familiarity: v.value,
                            due: v.due_ms,
                        })
                        .collect();
                    (mems, avg)
                }
                None => (Vec::new(), None),
            };
            (revs, mems, avg)
        });
        let sched_param = sched
            .as_ref()
            .map(|(r, s, a)| (r.as_slice(), s.clone(), a.clone()));
        b.items.push(item_of(
            &load_document(session, uid)?.doc,
            (folder, also_in),
            sched_param,
        ));
    }
    let base = scope.map_or_else(|| session.root.clone(), |s| session.root.join(s));
    files_under(&session.root, &base, &mut b.files);
    add_referenced_pictures(&session.root, &b.items, &mut b.files);
    Ok(b)
}

/// The zip of a JSON export: `export.json` and the files under `files/`.
pub fn export_json_zip(b: &Bundle, exported: &str) -> Result<Vec<u8>, ServiceError> {
    let mut entries = vec![(
        "export.json".to_owned(),
        crate::xfer_json::to_json(b, exported).into_bytes(),
    )];
    entries.extend(
        b.files
            .iter()
            .map(|(p, d)| (format!("files/{p}"), d.clone())),
    );
    write_zip(&entries).map_err(ServiceError::Invalid)
}
