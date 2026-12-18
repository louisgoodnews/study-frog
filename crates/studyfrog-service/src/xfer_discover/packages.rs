use super::*;

/// The Anki package files (`.apkg`) found in the usual download and document folders.
pub(super) fn packages(p: &Places) -> Vec<Found> {
    let mut out = Vec::new();
    for folder in PACKAGE_FOLDERS {
        let Ok(entries) = fs::read_dir(p.home.join(folder)) else {
            continue;
        };
        let mut names: Vec<_> = entries.filter_map(Result::ok).collect();
        names.sort_by_key(|e| e.file_name());
        for e in names {
            let name = e.file_name().to_string_lossy().into_owned();
            let is_package = name.to_lowercase().ends_with(".apkg") && !name.starts_with('.');
            let Some(meta) = e.metadata().ok().filter(|m| is_package && m.is_file()) else {
                continue;
            };
            out.push(Found {
                kind: FoundKind::AnkiPackage,
                name,
                path: e.path().display().to_string(),
                detail: format!("{} KB, in {folder}", meta.len().div_ceil(1024)),
            });
        }
    }
    out
}

/// The Anki profile folders found in the known data folders that hold a collection.
pub(super) fn profiles(p: &Places) -> Vec<Found> {
    let roots = [
        p.data.join("Anki2"),
        p.home.join(".var/app/net.ankiweb.Anki/data/Anki2"),
    ];
    let mut out: Vec<Found> = Vec::new();
    for root in roots {
        let Ok(entries) = fs::read_dir(&root) else {
            continue;
        };
        let mut dirs: Vec<_> = entries.filter_map(Result::ok).collect();
        dirs.sort_by_key(|e| e.file_name());
        for e in dirs {
            let has = e.path().join("collection.anki2").is_file();
            if has && !out.iter().any(|f| f.path == e.path().display().to_string()) {
                out.push(Found {
                    kind: FoundKind::AnkiProfile,
                    name: e.file_name().to_string_lossy().into_owned(),
                    path: e.path().display().to_string(),
                    detail: "export a deck from Anki as a package (.apkg, with \"Support older Anki versions\"), then pick the file".to_owned(),
                });
            }
        }
    }
    out
}

/// Everything importable that was found: Obsidian vaults, Anki packages, then Anki profiles.
pub fn discover(p: &Places) -> Vec<Found> {
    let mut all = obsidian(p);
    all.extend(packages(p));
    all.extend(profiles(p));
    all.truncate(MAX_FOUND);
    all
}
