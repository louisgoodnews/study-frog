//! The native "choose a folder" and "choose a file" dialogs, through the desktop portal (no GTK needed), and
//! the system program that opens a folder or a file (one table per operating system).

use std::path::PathBuf;

/// Ask the user for a file with one of these extensions (no dot). `None` when they cancel or the
/// portal is not available.
pub fn pick_file(extensions: &[&str]) -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Choose a file to import")
        .add_filter("Importable files", extensions)
        .pick_file()
}

/// Ask the user for a folder. `None` when they cancel or the portal is not available.
pub fn pick_folder() -> Option<PathBuf> {
    rfd::FileDialog::new()
        .set_title("Choose your vault folder")
        .pick_folder()
}

/// The system's program that opens a folder or a file: `xdg-open` on Linux and the BSDs, `open` on macOS,
/// `explorer` on Windows.
pub fn opener_program() -> &'static str {
    opener_for(std::env::consts::OS)
}

/// The opener for an operating system named as `std::env::consts::OS` names it. Kept apart from
/// [`opener_program`] so every row of the table can be tested on any platform.
pub fn opener_for(os: &str) -> &'static str {
    match os {
        "macos" => "open",
        "windows" => "explorer",
        _ => "xdg-open",
    }
}

/// Open `path` (a folder or an exported file) with the system's program. The program is started and
/// left to run; a thread waits for it so it leaves no zombie process behind.
pub fn open_path(path: &std::path::Path) -> Result<(), String> {
    let program = opener_program();
    let mut child = std::process::Command::new(program)
        .arg(path)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .map_err(|e| format!("{program} could not be started: {e}"))?;
    std::thread::spawn(move || child.wait());
    Ok(())
}
