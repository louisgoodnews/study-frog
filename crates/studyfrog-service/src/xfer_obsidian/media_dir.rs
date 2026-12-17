use super::*;

/// The vault folder for pictures imported from Obsidian.
pub(super) const MEDIA_DIR: &str = "images/obsidian";

/// The picture and PDF extensions imported from Obsidian.
pub(super) const PICTURES: [&str; 5] = ["png", "jpg", "jpeg", "gif", "pdf"];

/// The stack for notes whose folder name is empty or unsafe.
pub(super) const FALLBACK_STACK: &str = "Obsidian";

/// The lowercase extension of a file name; empty when it has none.
pub(super) fn extension(name: &str) -> String {
    name.rsplit_once('.')
        .map_or(String::new(), |(_, e)| e.to_lowercase())
}

/// A safe stack path for a folder of the vault; the fallback stack when nothing remains.
pub(super) fn clean_folder(dir: &str) -> String {
    let parts: Vec<String> = dir
        .split('/')
        .map(|p| {
            p.trim()
                .replace('\\', "-")
                .trim_start_matches('.')
                .to_owned()
        })
        .filter(|p| !p.is_empty())
        .collect();
    let folder = if parts.is_empty() {
        FALLBACK_STACK.to_owned()
    } else {
        parts.join("/")
    };
    if safe_folder(&folder) {
        folder
    } else {
        FALLBACK_STACK.to_owned()
    }
}

/// The picture entry named `name`, matched case-insensitively by its last segment.
pub(super) fn find_file<'a>(files: &'a [Entry], name: &str) -> Option<&'a Entry> {
    let base = name.rsplit('/').next().unwrap_or(name).to_lowercase();
    files.iter().find(|(p, _)| {
        p.rsplit('/')
            .next()
            .is_some_and(|n| n.to_lowercase() == base)
            && PICTURES.contains(&extension(p).as_str())
    })
}

/// Pictures embedded with `![[name.png]]` or linked with `![alt](name.png)` become links into the media folder; the files are collected.
pub(super) fn pictures(body: &str, files: &[Entry], b: &mut Bundle, embeds: &mut usize) -> String {
    let mut out = String::new();
    let mut rest = body;
    while let Some(i) = rest.find("![") {
        out.push_str(&rest[..i]);
        let after = &rest[i + 2..];
        let (name, len) = if let Some(inner) = after.strip_prefix('[') {
            inner
                .find("]]")
                .map(|e| {
                    (
                        inner[..e].split('|').next().unwrap_or_default().to_owned(),
                        e + 4,
                    )
                })
                .unwrap_or_default()
        } else {
            after
                .find("](")
                .and_then(|m| {
                    after[m + 2..]
                        .find(')')
                        .map(|e| (after[m + 2..m + 2 + e].to_owned(), m + 3 + e))
                })
                .unwrap_or_default()
        };
        let ext = extension(&name);
        if len == 0 || name.starts_with("http") {
            out.push_str("![");
            rest = after;
        } else if PICTURES.contains(&ext.as_str()) {
            if let Some((_, data)) = find_file(files, &name) {
                let target = format!("{MEDIA_DIR}/{}", name.rsplit('/').next().unwrap_or(&name));
                if !b.files.iter().any(|(p, _)| *p == target) {
                    b.files.push((target.clone(), data.clone()));
                }
                out.push_str(&format!("![]({target})"));
            } else {
                out.push_str(&rest[i..i + 2 + len]);
            }
            rest = &after[len..];
        } else {
            *embeds += 1;
            out.push_str(&rest[i..i + 2 + len]);
            rest = &after[len..];
        }
    }
    out + rest
}
