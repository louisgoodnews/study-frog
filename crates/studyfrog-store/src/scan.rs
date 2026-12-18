//! Reading and parsing vault files. A bad file never aborts a scan.

use std::collections::{HashMap, HashSet};

use studyfrog_core::settings::StackSettings;
use studyfrog_md::doc::{Doc, doc_meta};
use studyfrog_md::error::{ParseError, ParseErrorKind};
use studyfrog_md::ulid::format_ulid;
use studyfrog_md::validate::find_duplicate_ids;

use crate::error::StoreError;
use crate::stackcfg::{list_stack_configs, read_stack_settings};
use crate::stackmap::{owning_stack, parent_folder, stack_folders};
use crate::vault::{VaultFile, list_markdown};

pub use crate::scan_read::{parse_bytes, read_and_parse, read_error, read_file};

/// One file after reading: its hash and either a parsed document or the reason it failed.
#[derive(Debug, Clone, PartialEq)]
pub struct ScannedFile {
    /// Stat data.
    pub file: VaultFile,
    /// Content hash (0 when the file could not be read).
    pub hash: u64,
    /// Owning stack folder, `None` for the inbox.
    pub stack: Option<String>,
    /// Parsed document or error.
    pub outcome: Result<Doc, ParseError>,
}

/// Result of scanning a whole vault.
#[derive(Debug, Clone, PartialEq)]
pub struct Scan {
    /// Every Markdown file, sorted by relative path.
    pub files: Vec<ScannedFile>,
    /// Settings of each stack folder that has a valid `_stack.toml`.
    pub stack_settings: HashMap<String, StackSettings>,
    /// Stack settings files that could not be used: (relative path, message).
    pub config_errors: Vec<(String, String)>,
}

/// Replace the outcome of every file whose uid is shared with another file by an error.
pub fn mark_duplicates(files: &mut [ScannedFile]) {
    let ids: Vec<(String, _)> = files
        .iter()
        .filter_map(|f| {
            f.outcome
                .as_ref()
                .ok()
                .map(|d| (f.file.rel.clone(), doc_meta(d).uid))
        })
        .collect();
    for (uid, paths) in find_duplicate_ids(&ids) {
        let names: Vec<&str> = paths.iter().map(|p| p.as_str()).collect();
        let reason = format!(
            "id {} is used by several files: {}",
            format_ulid(uid),
            names.join(", ")
        );
        for f in files
            .iter_mut()
            .filter(|f| names.contains(&f.file.rel.as_str()))
        {
            f.outcome = Err(duplicate_error(reason.clone()));
        }
    }
}

/// The error recorded for a file whose id clashes with another file.
pub fn duplicate_error(reason: String) -> ParseError {
    ParseError {
        line: None,
        kind: ParseErrorKind::InvalidValue {
            key: "id".to_owned(),
            reason,
        },
    }
}

/// Scan a vault: list, read, parse, assign stacks, flag duplicate ids.
pub fn scan_vault(root: &std::path::Path) -> Result<Scan, StoreError> {
    let listed = list_markdown(root)?;
    let folders = stack_folders(&listed);
    let mut files: Vec<ScannedFile> = listed
        .into_iter()
        .map(|file| {
            let (hash, outcome) = read_and_parse(&file);
            let stack = owning_stack(&file.rel, &folders);
            ScannedFile {
                file,
                hash,
                stack,
                outcome,
            }
        })
        .collect();
    mark_duplicates(&mut files);
    let (stack_settings, config_errors) = read_stack_configs(root, &folders);
    Ok(Scan {
        files,
        stack_settings,
        config_errors,
    })
}

/// The stack settings found in the vault, with the folders and the paths of the config files.
type StackConfigs = (HashMap<String, StackSettings>, Vec<(String, String)>);

/// Reads the stack config files under a vault root for the given folders.
fn read_stack_configs(root: &std::path::Path, folders: &HashSet<String>) -> StackConfigs {
    let mut settings = HashMap::new();
    let mut errors = Vec::new();
    for file in list_stack_configs(root, folders) {
        match read_stack_settings(&file) {
            Ok(s) => {
                settings.insert(parent_folder(&file.rel).to_owned(), s);
            }
            Err(message) => errors.push((file.rel.clone(), message)),
        }
    }
    (settings, errors)
}
