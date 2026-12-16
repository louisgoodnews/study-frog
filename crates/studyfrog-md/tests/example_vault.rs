#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The world-capitals debugging vault (TASK-0383) parses, has unique ids, and every link resolves.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use studyfrog_md::doc::{Doc, doc_kind, doc_meta, doc_texts, kind_name};
use studyfrog_md::links::extract_wikilinks;
use studyfrog_md::parse::parse_doc;
use studyfrog_md::refs::references_of;
use studyfrog_md::ulid::format_ulid;

fn vault() -> PathBuf {
    Path::new(&std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| {
        std::env::var("CARGO_MANIFEST_DIR")
            .unwrap_or_else(|_| env!("CARGO_MANIFEST_DIR").to_owned())
            .to_owned()
    }))
    .join("../../examples/vaults/world-capitals")
}

fn markdown_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            markdown_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "md") {
            out.push(path);
        }
    }
}

fn docs() -> Vec<(PathBuf, Doc)> {
    let mut files = Vec::new();
    markdown_files(&vault(), &mut files);
    files.sort();
    let parse = |p: PathBuf| {
        let text = std::fs::read_to_string(&p).unwrap();
        let doc = parse_doc(&text).unwrap_or_else(|e| panic!("{}: {e:?}", p.display()));
        (p, doc)
    };
    files.into_iter().map(parse).collect()
}

fn body(doc: &Doc) -> String {
    doc_texts(doc).join("\n")
}

#[test]
fn every_file_parses_with_the_expected_kinds() {
    let docs = docs();
    let count = |k: &str| {
        docs.iter()
            .filter(|(_, d)| kind_name(doc_kind(d)) == k)
            .count()
    };
    assert_eq!(count("stack"), 7, "six continents and Tricky capitals");
    assert_eq!(count("card"), 194, "193 UN members and the Vatican");
    assert_eq!(count("question"), 13);
    assert_eq!(count("note"), 7, "six overviews and the index");
}

#[test]
fn ids_and_titles_are_unique() {
    let docs = docs();
    let ids: BTreeSet<_> = docs.iter().map(|(_, d)| doc_meta(d).uid).collect();
    let titles: BTreeSet<_> = docs
        .iter()
        .map(|(_, d)| doc_meta(d).title.clone())
        .collect();
    assert_eq!(ids.len(), docs.len());
    assert_eq!(titles.len(), docs.len());
}

#[test]
fn every_wikilink_resolves_to_a_title_or_alias() {
    let docs = docs();
    let names: BTreeSet<String> = docs
        .iter()
        .flat_map(|(_, d)| {
            std::iter::once(doc_meta(d).title.clone()).chain(doc_meta(d).aliases.clone())
        })
        .collect();
    for (path, doc) in &docs {
        for link in extract_wikilinks(&body(doc)) {
            assert!(
                names.contains(link.target),
                "{}: [[{}]]",
                path.display(),
                link.target
            );
        }
    }
}

#[test]
fn every_reference_names_an_existing_stack() {
    let docs = docs();
    let stacks: Vec<String> = docs
        .iter()
        .filter(|(_, d)| matches!(d, Doc::Stack(_)))
        .map(|(_, d)| format_ulid(doc_meta(d).uid))
        .collect();
    let refs: Vec<Vec<String>> = docs
        .iter()
        .map(|(_, d)| references_of(d))
        .filter(|r| !r.is_empty())
        .collect();
    assert_eq!(refs.len(), 13, "one card per tricky question");
    assert!(
        refs.iter().flatten().all(|id| stacks.contains(id)),
        "{refs:?}"
    );
}
