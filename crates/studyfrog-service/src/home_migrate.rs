//! Moving settings from the old configuration folder into `~/.local/share/studyfrog/config/`.
//! Only files that are missing in the new place are copied, so nothing the user has changed is
//! overwritten, and the old files are left where they are.

use std::fs;
use std::io;
use std::path::Path;

/// Name of the file holding provider keys; it is kept private to the user.
pub const SECRETS_FILE: &str = "secrets.toml";

/// Copy every file under `from` that has no counterpart under `to`. Returns how many were copied.
/// A missing `from` copies nothing.
pub fn copy_missing(from: &Path, to: &Path) -> io::Result<usize> {
    if !from.is_dir() {
        return Ok(0);
    }
    fs::create_dir_all(to)?;
    let mut copied = 0;
    for entry in fs::read_dir(from)? {
        let entry = entry?;
        let (src, dst) = (entry.path(), to.join(entry.file_name()));
        if entry.file_type()?.is_dir() {
            copied += copy_missing(&src, &dst)?;
        } else if !dst.exists() {
            fs::copy(&src, &dst)?;
            copied += 1;
        }
    }
    restrict_secrets(to)?;
    Ok(copied)
}

/// Make the keys file readable by its owner only. A missing file is not an error.
#[cfg(unix)]
pub fn restrict_secrets(dir: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let path = dir.join(SECRETS_FILE);
    if path.is_file() {
        fs::set_permissions(&path, fs::Permissions::from_mode(0o600))?;
    }
    Ok(())
}

/// Other systems have no such permission bits.
#[cfg(not(unix))]
pub fn restrict_secrets(_dir: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn copies_only_what_is_missing_and_keeps_existing_files() {
        let base = std::env::temp_dir().join(format!("studyfrog-migrate-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let (old, new) = (base.join("old"), base.join("new"));
        fs::create_dir_all(old.join("profiles/work")).unwrap();
        fs::create_dir_all(&new).unwrap();
        fs::write(old.join("app.toml"), "old").unwrap();
        fs::write(old.join("profiles/work/app.toml"), "work").unwrap();
        fs::write(old.join(SECRETS_FILE), "key").unwrap();
        fs::write(new.join("app.toml"), "kept").unwrap();

        assert_eq!(copy_missing(&old, &new).unwrap(), 2);
        assert_eq!(fs::read_to_string(new.join("app.toml")).unwrap(), "kept");
        assert_eq!(
            fs::read_to_string(new.join("profiles/work/app.toml")).unwrap(),
            "work"
        );
        assert_eq!(
            copy_missing(&old, &new).unwrap(),
            0,
            "second run copies nothing"
        );
        assert_eq!(copy_missing(&base.join("absent"), &new).unwrap(), 0);
        let _ = fs::remove_dir_all(&base);
    }
}
