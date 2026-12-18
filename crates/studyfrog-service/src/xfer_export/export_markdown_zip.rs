use super::*;

/// The zip of a Markdown export: the vault's own files of the scope, with the pictures and PDFs.
pub fn export_markdown_zip(
    session: &VaultSession,
    scope: Option<&str>,
) -> Result<Vec<u8>, ServiceError> {
    let mut entries = Vec::new();
    for (_, m) in load_item_meta(&session.conn).map_err(ServiceError::Store)? {
        if m.stack.as_deref().is_some_and(|f| in_scope(f, scope)) {
            entries.push((
                m.path.clone(),
                fs::read(session.root.join(&m.path)).unwrap_or_default(),
            ));
        }
    }
    for s in load_overview(&session.conn)
        .map_err(ServiceError::Store)?
        .stacks
        .iter()
        .filter(|s| in_scope(&s.folder, scope))
    {
        let path = format!("{}/_stack.md", s.folder);
        entries.push((
            path.clone(),
            fs::read(session.root.join(path)).unwrap_or_default(),
        ));
    }
    entries.sort();
    entries.extend(export_bundle(session, scope, false)?.files);
    write_zip(&entries).map_err(ServiceError::Invalid)
}
