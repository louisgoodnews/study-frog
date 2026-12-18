use super::*;

/// The path of a config file in the config folder, or None when it is not there.
fn config_file(opts: &BackupOptions<'_>, file: &str) -> Option<PathBuf> {
    opts.config_dir
        .map(|d| d.join(file))
        .filter(|p| p.is_file())
}

/// Writes the backup archive of a vault to a target path, from a snapshot of its database.
pub(super) fn write_archive(
    session: &VaultSession,
    vault: &str,
    (target, snapshot): (&Path, &Path),
    opts: BackupOptions<'_>,
) -> Result<BackupReport, ServiceError> {
    session
        .conn
        .execute("VACUUM INTO ?1", [snapshot.to_string_lossy().as_ref()])
        .map_err(|e| ServiceError::Io(format!("could not copy the database: {e}")))?;
    let files = vault_files(&session.root)?;
    let settings = config_file(&opts, APP_CONFIG_FILE);
    let keys = config_file(&opts, SECRETS_FILE).filter(|_| opts.include_keys);
    let mtime = u64::try_from(opts.now_ms / 1000).unwrap_or(0);
    let mut total = 0_u64;
    for f in &files {
        total += fs::metadata(session.root.join(f))
            .map_err(|e| io_err(&session.root, e))?
            .len();
    }
    let manifest = Manifest {
        format: BACKUP_FORMAT,
        created_ms: opts.now_ms,
        app_version: opts.app_version.to_owned(),
        vault_name: vault.to_owned(),
        files: u32::try_from(files.len()).unwrap_or(u32::MAX),
        bytes: total,
        has_settings: settings.is_some(),
        has_keys: keys.is_some(),
    };
    let out = File::create(target).map_err(|e| io_err(target, e))?;
    let mut w = BufWriter::new(out);
    tar_bytes(
        &mut w,
        MANIFEST_FILE,
        render_manifest(&manifest).as_bytes(),
        mtime,
    )
    .map_err(|e| io_err(target, e))?;
    add_file(&mut w, DATABASE_ENTRY, snapshot, mtime)?;
    for f in &files {
        add_file(
            &mut w,
            &format!("{VAULT_PREFIX}{f}"),
            &session.root.join(f),
            mtime,
        )?;
    }
    let providers = config_file(&opts, "providers.toml");
    for (entry, path) in [
        (SETTINGS_ENTRY, &settings),
        (KEYS_ENTRY, &keys),
        (PROVIDERS_ENTRY, &providers),
    ] {
        if let Some(p) = path {
            add_file(&mut w, entry, p, mtime)?;
        }
    }
    tar_finish(&mut w).map_err(|e| io_err(target, e))?;
    w.flush().map_err(|e| io_err(target, e))?;
    let archive_bytes = fs::metadata(target).map_err(|e| io_err(target, e))?.len();
    Ok(BackupReport {
        path: target.to_owned(),
        manifest,
        archive_bytes,
    })
}
