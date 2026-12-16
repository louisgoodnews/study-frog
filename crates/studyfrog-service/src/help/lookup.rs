//! How a page is found: a supplied page by its id, a user page by its file name or title, and a wikilink target resolved.

use crate::help_pages::PAGES;

use super::types::{HelpPage, PageRef, UserPage};

/// The supplied page with this id.
pub fn supplied(id: &str) -> Option<&'static HelpPage> {
    PAGES.iter().find(|p| p.id == id)
}

/// The title of a page: its first `# ` heading, or `fallback` when it has none.
pub fn title_of<'a>(text: &'a str, fallback: &'a str) -> &'a str {
    text.lines()
        .find_map(|l| l.strip_prefix("# "))
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .unwrap_or(fallback)
}

/// The title of a user page.
pub fn user_title(page: &UserPage) -> &str {
    title_of(&page.text, &page.file)
}

/// The page a wikilink target points to: a supplied id, then a user page by file name, then any page by
/// title (case does not matter).
pub fn resolve(target: &str, user: &[UserPage]) -> Option<PageRef> {
    let t = target.trim();
    let by_id = supplied(t).map(|p| PageRef::Supplied(p.id.to_owned()));
    let by_file = || {
        user.iter()
            .find(|u| u.file.eq_ignore_ascii_case(t))
            .map(|u| PageRef::User(u.file.clone()))
    };
    let by_title = || {
        PAGES
            .iter()
            .find(|p| title_of(p.text, p.id).eq_ignore_ascii_case(t))
            .map(|p| PageRef::Supplied(p.id.to_owned()))
            .or_else(|| {
                user.iter()
                    .find(|u| user_title(u).eq_ignore_ascii_case(t))
                    .map(|u| PageRef::User(u.file.clone()))
            })
    };
    by_id.or_else(by_file).or_else(by_title)
}
