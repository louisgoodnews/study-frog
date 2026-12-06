//! The vault text a wiki request is sent with: the chosen stacks and their items, cut to a budget.

use studyfrog_agent::wiki::ContextItem;
use studyfrog_core::plan::{ItemKind, item_kind_name};
use studyfrog_md::ulid::format_ulid;
use studyfrog_store::home::{IndexRow, item_index};
use studyfrog_store::overview::load_overview;

use crate::content::{ItemContent, load_item_content};
use crate::session::{ServiceError, VaultSession};

/// Most characters of item text sent in one request.
pub const CONTEXT_BUDGET: usize = 30_000;
/// Most characters of one item.
pub const ITEM_BUDGET: usize = 3_000;

/// What a wiki request will contain.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct WikiContext {
    /// The stacks as (folder, title).
    pub stacks: Vec<(String, String)>,
    /// The items.
    pub items: Vec<ContextItem>,
    /// Items left out for lack of room.
    pub left_out: usize,
    /// Characters of item text.
    pub chars: usize,
}

/// Whether the stack at `folder` is `outer` or one of the stacks inside it.
fn inside(folder: &str, outer: &str) -> bool {
    folder == outer || folder.starts_with(&format!("{outer}/"))
}

/// The text sent for one item: a note's answer, or a card's or question's front and back, cut to the item budget.
fn text_of(kind: ItemKind, c: &ItemContent) -> String {
    let text = match kind {
        ItemKind::Note => c.answer.clone(),
        _ => format!("Front: {}\nBack: {}", c.prompt, c.answer),
    };
    text.chars().take(ITEM_BUDGET).collect()
}

/// The text of every item in the chosen stacks (and the stacks inside them), as much as fits.
pub fn wiki_context(
    session: &VaultSession,
    folders: &[String],
) -> Result<WikiContext, ServiceError> {
    let store = ServiceError::Store;
    let stacks: Vec<(String, String)> = load_overview(&session.conn)
        .map_err(store)?
        .stacks
        .into_iter()
        .filter(|s| folders.iter().any(|f| inside(&s.folder, f)))
        .map(|s| (s.folder, s.title))
        .collect();
    let mut out = WikiContext {
        stacks,
        ..WikiContext::default()
    };
    let rows: Vec<IndexRow> = item_index(&session.conn)
        .map_err(store)?
        .into_iter()
        .filter(|i| {
            let there = |f: &str| out.stacks.iter().any(|(s, _)| s == f);
            i.stack.as_deref().is_some_and(there) || i.also_in.iter().any(|f| there(f))
        })
        .collect();
    for row in rows {
        let content = load_item_content(session, row.uid)?;
        let text = text_of(row.kind, &content);
        if out.chars + text.chars().count() > CONTEXT_BUDGET {
            out.left_out += 1;
            continue;
        }
        out.chars += text.chars().count();
        out.items.push(ContextItem {
            uid: format_ulid(row.uid),
            kind: item_kind_name(row.kind).to_owned(),
            title: row.title,
            stack: row.stack.unwrap_or_default(),
            text,
        });
    }
    Ok(out)
}
