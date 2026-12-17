use super::*;

/// The archive path prefix of vault files.
pub(super) const VAULT_PREFIX: &str = "vault/";

/// The archive path of the index database.
pub(super) const DATABASE_ENTRY: &str = "database/index.sqlite";

/// The archive path of the app settings file.
pub(super) const SETTINGS_ENTRY: &str = "config/app.toml";

/// The archive path of the secrets file.
pub(super) const KEYS_ENTRY: &str = "config/secrets.toml";

/// The archive path of the providers file.
pub(super) const PROVIDERS_ENTRY: &str = "config/providers.toml";

/// The file of the API keys in the config folder.
pub const SECRETS_FILE: &str = "secrets.toml";

/// The hidden folder StudyFrog keeps inside a vault.
pub(super) const INDEX_DIR: &str = ".studyfrog";

/// Wraps an I/O error on `path` as a `ServiceError::Io` that names the path.
pub(crate) fn io_err(path: &Path, e: std::io::Error) -> ServiceError {
    ServiceError::Io(format!("{}: {e}", path.display()))
}

/// What to put in a backup besides the vault.
#[derive(Debug, Clone, Copy)]
pub struct BackupOptions<'a> {
    /// The user's config folder (settings and keys), if there is one.
    pub config_dir: Option<&'a Path>,
    /// Include the API keys.
    pub include_keys: bool,
    /// The time to record, in Unix milliseconds.
    pub now_ms: i64,
    /// The program version to record.
    pub app_version: &'a str,
}

/// What a finished backup is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupReport {
    /// The archive.
    pub path: PathBuf,
    /// What it holds.
    pub manifest: Manifest,
    /// The archive's size in bytes.
    pub archive_bytes: u64,
}

/// Every file under `root` (relative, `/`-separated), skipping the index folder and links.
pub(super) fn vault_files(root: &Path) -> Result<Vec<String>, ServiceError> {
    let mut out = Vec::new();
    let mut todo = vec![PathBuf::new()];
    while let Some(rel) = todo.pop() {
        let dir = root.join(&rel);
        for entry in fs::read_dir(&dir).map_err(|e| io_err(&dir, e))? {
            let entry = entry.map_err(|e| io_err(&dir, e))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            let kind = entry.file_type().map_err(|e| io_err(&dir, e))?;
            let rel_path = rel.join(&name);
            if kind.is_dir() && !(rel.as_os_str().is_empty() && name == INDEX_DIR) {
                todo.push(rel_path);
            } else if kind.is_file() && !name.ends_with(".tmp") {
                out.push(rel_path.to_string_lossy().replace('\\', "/"));
            }
        }
    }
    out.sort();
    Ok(out)
}

/// The file name of a backup of `vault` taken at `now_ms`: `studyfrog-<vault>-<date>.tar`, with unsafe characters replaced by `-`.
pub(super) fn archive_name(vault: &str, now_ms: i64) -> String {
    let day = chrono::DateTime::from_timestamp_millis(now_ms)
        .map_or_else(String::new, |t| t.format("%Y%m%d-%H%M%S").to_string());
    let safe: String = vault
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' {
                c
            } else {
                '-'
            }
        })
        .collect();
    format!("studyfrog-{safe}-{day}.tar")
}

/// Appends the file at `path` to the tar archive `w` as `entry`, with padding; fails when the file changes while it is copied.
pub(super) fn add_file(
    w: &mut impl Write,
    entry: &str,
    path: &Path,
    mtime: u64,
) -> Result<u64, ServiceError> {
    let size = fs::metadata(path).map_err(|e| io_err(path, e))?.len();
    tar_header(w, entry, size, mtime).map_err(|e| io_err(path, e))?;
    let mut f = File::open(path).map_err(|e| io_err(path, e))?;
    let copied = std::io::copy(&mut f, w).map_err(|e| io_err(path, e))?;
    if copied != size {
        return Err(ServiceError::Io(format!(
            "{} changed while it was being copied; try again",
            path.display()
        )));
    }
    tar_padding(w, size).map_err(|e| io_err(path, e))?;
    Ok(size)
}

/// Write a backup of the open vault into `dest_dir`.
pub fn create_backup(
    session: &VaultSession,
    dest_dir: &Path,
    opts: BackupOptions<'_>,
) -> Result<BackupReport, ServiceError> {
    fs::create_dir_all(dest_dir).map_err(|e| io_err(dest_dir, e))?;
    let name = session
        .root
        .file_name()
        .map_or_else(|| "vault".to_owned(), |n| n.to_string_lossy().into_owned());
    let target = dest_dir.join(archive_name(&name, opts.now_ms));
    if target.exists() {
        return Err(ServiceError::Invalid(format!(
            "{} already exists; wait a second and try again",
            target.display()
        )));
    }
    let snapshot = dest_dir.join(format!(".studyfrog-snapshot-{}.tmp", std::process::id()));
    let _ = fs::remove_file(&snapshot);
    let result = write_archive(session, &name, (&target, &snapshot), opts);
    let _ = fs::remove_file(&snapshot);
    if result.is_err() {
        let _ = fs::remove_file(&target);
    }
    result
}

/// The path of `file` in the configured config folder, when that file exists.
pub(super) fn config_file(opts: &BackupOptions<'_>, file: &str) -> Option<PathBuf> {
    opts.config_dir
        .map(|d| d.join(file))
        .filter(|p| p.is_file())
}
