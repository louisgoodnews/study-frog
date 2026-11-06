//! Where StudyFrog keeps its application files: `~/.local/share/studyfrog/`. Pure: the caller reads the
//! environment and passes the values in.
//!
//! ```text
//! studyfrog/
//! ├── config/        app.toml, profiles.toml, secrets.toml, profiles/<name>/
//! ├── logs/          studyfrog.log (text), console.jsonl (JSON Lines)
//! ├── models/        downloaded local models
//! └── run/           control socket and lock files of a running instance
//! ```

use std::path::{Path, PathBuf};

/// The folders of the application files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HomeLayout {
    /// The application folder itself.
    pub root: PathBuf,
    /// Settings and profiles.
    pub config: PathBuf,
    /// Logs.
    pub logs: PathBuf,
    /// Local models.
    pub models: PathBuf,
    /// Runtime files of a running instance.
    pub run: PathBuf,
}

/// The two log files.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LogFiles {
    /// Human-readable, timestamped lines.
    pub text: PathBuf,
    /// One JSON object per line, for tools and agents.
    pub jsonl: PathBuf,
}

/// Name of the text log.
pub const TEXT_LOG: &str = "studyfrog.log";
/// Name of the JSON Lines log.
pub const JSONL_LOG: &str = "console.jsonl";

fn non_empty(v: Option<&str>) -> Option<&Path> {
    v.filter(|s| !s.is_empty()).map(Path::new)
}

/// The application folder: `STUDYFROG_HOME` when set, else `$XDG_DATA_HOME/studyfrog`, else
/// `$HOME/.local/share/studyfrog`.
pub fn studyfrog_root(
    studyfrog_home: Option<&str>,
    xdg_data_home: Option<&str>,
    home: Option<&str>,
) -> Option<PathBuf> {
    if let Some(dir) = non_empty(studyfrog_home) {
        return Some(dir.to_path_buf());
    }
    let base = non_empty(xdg_data_home)
        .map(Path::to_path_buf)
        .or_else(|| non_empty(home).map(|h| h.join(".local").join("share")))?;
    Some(base.join("studyfrog"))
}

/// All folders below the application folder.
pub fn home_layout(root: &Path) -> HomeLayout {
    HomeLayout {
        root: root.to_path_buf(),
        config: root.join("config"),
        logs: root.join("logs"),
        models: root.join("models"),
        run: root.join("run"),
    }
}

/// The log files in `layout`.
pub fn log_files(layout: &HomeLayout) -> LogFiles {
    LogFiles {
        text: layout.logs.join(TEXT_LOG),
        jsonl: layout.logs.join(JSONL_LOG),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn override_wins_over_xdg_and_home() {
        let r = studyfrog_root(Some("/tmp/x"), Some("/xdg"), Some("/home/u"));
        assert_eq!(r, Some(PathBuf::from("/tmp/x")));
    }

    #[test]
    fn xdg_data_home_then_home_local_share() {
        assert_eq!(
            studyfrog_root(None, Some("/xdg"), Some("/home/u")),
            Some(PathBuf::from("/xdg/studyfrog"))
        );
        assert_eq!(
            studyfrog_root(Some(""), Some(""), Some("/home/u")),
            Some(PathBuf::from("/home/u/.local/share/studyfrog"))
        );
    }

    #[test]
    fn nothing_known_gives_none() {
        assert_eq!(studyfrog_root(None, None, None), None);
    }

    #[test]
    fn layout_has_the_documented_folders() {
        let l = home_layout(Path::new("/h/studyfrog"));
        assert_eq!(l.config, PathBuf::from("/h/studyfrog/config"));
        assert_eq!(l.logs, PathBuf::from("/h/studyfrog/logs"));
        let f = log_files(&l);
        assert_eq!(f.text, PathBuf::from("/h/studyfrog/logs/studyfrog.log"));
        assert_eq!(f.jsonl, PathBuf::from("/h/studyfrog/logs/console.jsonl"));
    }
}
