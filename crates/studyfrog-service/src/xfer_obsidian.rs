//! The Obsidian importer: a vault folder (or a zip of one) becomes a bundle. Folders become stacks, Markdown files become notes with
//! their front matter, wikilinks, tags and pictures; syntax StudyFrog does not support stays as text and is counted for the preview.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use studyfrog_core::plan::ItemKind;

use crate::xfer_model::{Bundle, XStack, item, safe_folder};
use crate::xfer_obsidian_front::{count_unsupported, inline_tags, read_front, split_front};
use crate::xfer_plan::MAX_ITEMS;
use crate::xfer_zip::{Entry, MAX_ENTRY, MAX_FILES};

/// The folder inside a vault where media files from an Obsidian import are stored.
const MEDIA_DIR: &str = "images/obsidian";
/// The picture and PDF file extensions that an Obsidian import copies as media.
const PICTURES: [&str; 5] = ["png", "jpg", "jpeg", "gif", "pdf"];
/// The stack name used for Obsidian notes that have no folder.
const FALLBACK_STACK: &str = "Obsidian";

/// The lower-case extension of a file name, or an empty text when it has none.
fn extension(name: &str) -> String {
    name.rsplit_once('.')
        .map_or(String::new(), |(_, e)| e.to_lowercase())
}

/// The vault folder for an Obsidian folder path, with empty and dot parts removed.
fn clean_folder(dir: &str) -> String {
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

/// Finds a file in a list of entries by its base name, ignoring case.
fn find_file<'a>(files: &'a [Entry], name: &str) -> Option<&'a Entry> {
    let base = name.rsplit('/').next().unwrap_or(name).to_lowercase();
    files.iter().find(|(p, _)| {
        p.rsplit('/')
            .next()
            .is_some_and(|n| n.to_lowercase() == base)
            && PICTURES.contains(&extension(p).as_str())
    })
}

/// Pictures embedded with `![[name.png]]` or linked with `![alt](name.png)` become links into the media folder; the files are collected.
fn pictures(body: &str, files: &[Entry], b: &mut Bundle, embeds: &mut usize) -> String {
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

mod entries;
pub use entries::*;
