//! Repairing imported cards: literal escape sequences and truncated titles are fixed in place.

use std::fs;

use studyfrog_md::doc::Doc;
use studyfrog_md::parse::parse_doc;

use super::text::unescape_newlines;

/// Repair existing card files in `root` that have literal `\n` sequences or 60-char truncated titles.
pub fn repair_imported_cards(conn: &rusqlite::Connection, root: &std::path::Path) {
    let Ok(files) = studyfrog_store::vault::list_markdown(root) else {
        return;
    };
    for f in files {
        let Ok(raw) = fs::read_to_string(&f.abs) else {
            continue;
        };
        let Ok(Doc::Card(mut c)) = parse_doc(&raw) else {
            continue;
        };
        let (front, back) = (unescape_newlines(&c.front), unescape_newlines(&c.back));
        let full_title = crate::create::default_card_title(&front);
        let truncated = c.meta.title.chars().count() == 60
            && full_title.chars().count() > 60
            && full_title.starts_with(&c.meta.title)
            && crate::create::check_title(&full_title).is_ok();
        if front != c.front || back != c.back || truncated {
            c.front = front;
            c.back = back;
            if truncated {
                c.meta.title = full_title;
            }
            if let Ok(rendered) = studyfrog_md::render::render_doc(&Doc::Card(c))
                && crate::create::write_new(&f.abs, &rendered).is_ok()
            {
                let _ = conn.execute("UPDATE file SET size = -1 WHERE path = ?1", [&f.rel]);
            }
        }
    }
}
