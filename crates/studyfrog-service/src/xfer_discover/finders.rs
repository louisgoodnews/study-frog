use super::*;

/// The Obsidian vaults found on this machine, from Obsidian's config file.
fn obsidian(p: &Places) -> Vec<Found> {
    let files = [
        p.config.join("obsidian/obsidian.json"),
        p.home
            .join(".var/app/md.obsidian.Obsidian/config/obsidian/obsidian.json"),
        p.home
            .join("snap/obsidian/current/.config/obsidian/obsidian.json"),
    ];
    let mut out: Vec<Found> = Vec::new();
    for path in files.iter().flat_map(|f| vault_paths(f)) {
        let dir = Path::new(&path);
        if !dir.is_absolute() || !dir.is_dir() || out.iter().any(|f| f.path == path) {
            continue;
        }
        let mut n = 0;
        count_markdown(dir, &mut n);
        let detail = if n > COUNT_CAP {
            format!("more than {COUNT_CAP} Markdown files")
        } else {
            format!("{n} Markdown file{}", if n == 1 { "" } else { "s" })
        };
        let name = dir
            .file_name()
            .map_or(path.clone(), |s| s.to_string_lossy().into_owned());
        out.push(Found {
            kind: FoundKind::ObsidianVault,
            name,
            path,
            detail,
        });
    }
    out
}

/// The study-app data found in the known package folders of this machine.
fn packages(p: &Places) -> Vec<Found> {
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

/// The Anki profile folders found on this machine.
fn profiles(p: &Places) -> Vec<Found> {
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
