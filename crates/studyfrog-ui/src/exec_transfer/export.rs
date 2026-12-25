//! Exporting the library to a file in the chosen format, and reporting where it was written.
use std::fs;
use std::path::Path;

use studyfrog_core::civil::{date_from_days, format_date};
use studyfrog_service::xfer_csv::to_csv;
use studyfrog_service::xfer_export::{export_bundle, export_json_zip, export_markdown_zip};

use crate::exec::Worker;
use crate::transfer_ui::Format;
use crate::view::help::tr;

/// Write the library to a file in the chosen format, and return the file's path.
pub(super) fn export(
    w: &Worker,
    job: (&str, Option<&str>, Format, bool),
    now_ns: i64,
) -> Result<String, String> {
    let (folder, scope, format, scheduling) = job;
    let session = w.session.as_ref().ok_or_else(|| tr("ui-exec-no-vault"))?;
    if folder.is_empty() || !Path::new(folder).is_dir() {
        return Err(tr("ui-exec-export-no-dir"));
    }
    let day = format_date(date_from_days(now_ns / 1_000_000 / 86_400_000));
    let name = scope.map_or("library".to_owned(), |s| s.replace('/', "-"));
    let exported = format!("{day}T00:00:00Z");
    let (ext, bytes) = match format {
        Format::Json => (
            "zip",
            export_json_zip(
                &export_bundle(session, scope, scheduling).map_err(|e| e.to_string())?,
                &exported,
            ),
        ),
        Format::Toml => (
            "toml",
            export_bundle(session, scope, scheduling)
                .map(|b| studyfrog_service::xfer_toml::to_toml(&b, &exported).into_bytes()),
        ),
        Format::Ron => (
            "ron",
            export_bundle(session, scope, scheduling)
                .map(|b| studyfrog_service::xfer_ron::to_ron(&b, &exported).into_bytes()),
        ),
        Format::Csv => (
            "csv",
            export_bundle(session, scope, false).map(|b| to_csv(&b).into_bytes()),
        ),
        Format::Markdown => ("zip", export_markdown_zip(session, scope)),
    };
    let target = Path::new(folder).join(format!("studyfrog-{name}-{day}.{ext}"));
    fs::write(&target, bytes.map_err(|e| e.to_string())?)
        .map_err(|e| format!("{}: {e}", target.display()))?;
    Ok(target.display().to_string())
}
