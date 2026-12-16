//! Reading a path from disk: a CSV or TSV file with the user's choices, or any file or vault folder.

use std::fs;
use std::path::Path;

use super::lookup::adapter_for;
use crate::xfer_layouts::CSV_LAYOUT;
use crate::xfer_model::Bundle;
use crate::xfer_zip::MAX_ENTRY;

/// Read a CSV or TSV file with the user's choices; the result also tells how it was read and every problem.
pub fn read_csv_source(
    path: &Path,
    options: &crate::xfer_csv_map::CsvOptions,
) -> Result<crate::xfer_csv_map::CsvRead, String> {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let meta = fs::metadata(path).map_err(|e| format!("{name}: {e}"))?;
    if meta.len() > MAX_ENTRY * 4 {
        return Err(format!("{name} is too large to import"));
    }
    let bytes = fs::read(path).map_err(|e| format!("{name}: {e}"))?;
    crate::xfer_csv::read_cards(&bytes, options)
        .map_err(|e| format!("{name}: {e}. {} expects: {CSV_LAYOUT}", "CSV or TSV cards"))
}

/// Read a file or an Obsidian vault folder, and say which adapter read it.
pub fn read_source(path: &Path) -> Result<(Bundle, &'static str), String> {
    if path.is_dir() {
        return crate::xfer_obsidian::from_folder(path).map(|b| (b, "Obsidian vault (folder)"));
    }
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let adapter = adapter_for(&name).ok_or_else(|| format!("{name}: no importer reads this kind of file; supported: json, toml, ron, zip, csv, tsv, apkg, pdf, md or an Obsidian vault folder"))?;
    let meta = fs::metadata(path).map_err(|e| format!("{name}: {e}"))?;
    if meta.len() > MAX_ENTRY * 4 {
        return Err(format!("{name} is too large to import"));
    }
    let bytes = fs::read(path).map_err(|e| format!("{name}: {e}"))?;
    let mut bundle = (adapter.read)(&bytes)
        .map_err(|e| format!("{name}: {e}. {} expects: {}", adapter.name, adapter.layout))?;
    if adapter.name == crate::xfer_pdf::PDF_NAME {
        crate::xfer_pdf::name_cards(&mut bundle, &name);
    }
    Ok((bundle, adapter.name))
}
