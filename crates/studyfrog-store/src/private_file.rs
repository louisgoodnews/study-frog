//! Owner-only private files, such as the provider keys. On Unix the file gets mode `0600`; on
//! Windows the step is in `private_file_windows.rs`.

#[cfg(unix)]
use std::io;
#[cfg(unix)]
use std::path::Path;

/// Make the file readable and writable by its owner only (mode `0600`). A missing file is an error.
#[cfg(unix)]
pub fn secure_file(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
}

#[cfg(windows)]
pub use crate::private_file_windows::secure_file;

#[cfg(test)]
mod tests {
    use super::secure_file;

    #[cfg(unix)]
    #[test]
    fn secure_file_sets_owner_only_mode() {
        use std::os::unix::fs::PermissionsExt;
        let dir = std::env::temp_dir().join(format!("sf-private-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("secrets.toml");
        std::fs::write(&path, "k = 1\n").unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o644)).unwrap();
        secure_file(&path).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode();
        assert_eq!(mode & 0o777, 0o600);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn secure_file_accepts_an_existing_file() {
        let path = std::env::temp_dir().join("sf-private-windows-0001.toml");
        std::fs::write(&path, "k = 1\n").unwrap();
        assert!(secure_file(&path).is_ok());
        std::fs::remove_file(&path).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn secure_file_reports_a_missing_file() {
        let missing = std::env::temp_dir().join("sf-private-no-such-file-0001");
        assert!(secure_file(&missing).is_err());
    }
}
