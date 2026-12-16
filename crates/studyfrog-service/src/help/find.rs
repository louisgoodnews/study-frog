//! The search over the help pages, and the list of links that point to no supplied page.

use studyfrog_md::links::extract_wikilinks;

use crate::help_pages::PAGES;

use super::lookup::{supplied, title_of, user_title};
use super::types::{Hit, MAX_HITS, PageRef, UserPage};

/// Every (page id, target) of a supplied page whose link points to no supplied page.
pub fn broken_links() -> Vec<(&'static str, String)> {
    PAGES
        .iter()
        .flat_map(|p| {
            extract_wikilinks(p.text)
                .into_iter()
                .map(move |l| (p.id, l))
        })
        .filter(|(_, l)| supplied(l.target.trim()).is_none())
        .map(|(id, l)| (id, l.target.to_owned()))
        .collect()
}

/// The first line of `text` that contains `needle` and is not a heading, cut to a short snippet.
fn snippet_of(text: &str, needle: &str) -> Option<String> {
    text.lines()
        .filter(|l| !l.starts_with("# "))
        .find(|l| l.to_lowercase().contains(needle))
        .map(|l| cut(l.trim(), 120))
}

/// `text` shortened to at most `max` characters, with an ellipsis when it was cut.
fn cut(text: &str, max: usize) -> String {
    if text.chars().count() <= max {
        return text.to_owned();
    }
    let short: String = text.chars().take(max - 1).collect();
    format!("{}…", short.trim_end())
}

/// The first line of `text` that is not blank and not a heading, cut to a short snippet.
fn first_line(text: &str) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))
        .unwrap_or("");
    cut(line, 120)
}

/// The search hit for one page, or none when neither its title nor its text contains `needle`; a title match ranks first.
fn hit(page: PageRef, title: &str, text: &str, needle: &str) -> Option<(u8, Hit)> {
    let in_title = title.to_lowercase().contains(needle);
    let snippet = if in_title {
        Some(first_line(text))
    } else {
        snippet_of(text, needle)
    };
    snippet.map(|snippet| {
        let rank = u8::from(!in_title);
        let title = title.to_owned();
        (
            rank,
            Hit {
                page,
                title,
                snippet,
            },
        )
    })
}

/// The pages whose title or text contains `query` (case does not matter): title matches first, then the
/// rest, supplied before user pages within each, at most [`MAX_HITS`].
pub fn search(query: &str, user: &[UserPage]) -> Vec<Hit> {
    let needle = query.trim().to_lowercase();
    if needle.is_empty() {
        return Vec::new();
    }
    let supplied = PAGES.iter().filter_map(|p| {
        let page = PageRef::Supplied(p.id.to_owned());
        hit(page, title_of(p.text, p.id), p.text, &needle)
    });
    let own = user.iter().filter_map(|u| {
        let page = PageRef::User(u.file.clone());
        hit(page, user_title(u), &u.text, &needle)
    });
    let mut found: Vec<(u8, Hit)> = supplied.chain(own).collect();
    found.sort_by_key(|(rank, _)| *rank);
    found.into_iter().take(MAX_HITS).map(|(_, h)| h).collect()
}
