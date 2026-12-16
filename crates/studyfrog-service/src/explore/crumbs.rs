//! The breadcrumb trail above a scope: "All", then each stack up to it, then the item.

use studyfrog_store::home::IndexRow;
use studyfrog_store::overview::StackRow;

use crate::explore_types::Scope;

/// The breadcrumbs of a scope, from the vault down to the scope itself.
pub(super) fn crumbs(
    scope: &Scope,
    stacks: &[StackRow],
    index: &[IndexRow],
) -> Vec<(String, Scope)> {
    let mut out = vec![("All".to_owned(), Scope::Vault)];
    let folder = match scope {
        Scope::Vault => return out,
        Scope::Stack(f) => Some(f.clone()),
        Scope::Item(u) => index
            .iter()
            .find(|i| i.uid == *u)
            .and_then(|i| i.stack.clone()),
    };
    let mut chain = Vec::new();
    let mut at = folder.and_then(|f| stacks.iter().find(|s| s.folder == f));
    while let Some(s) = at {
        chain.push((s.title.clone(), Scope::Stack(s.folder.clone())));
        at = s
            .parent
            .as_deref()
            .and_then(|p| stacks.iter().find(|x| x.folder == p));
    }
    out.extend(chain.into_iter().rev());
    if let Scope::Item(u) = scope {
        let title = index
            .iter()
            .find(|i| i.uid == *u)
            .map_or("Item", |i| i.title.as_str());
        out.push((title.to_owned(), scope.clone()));
    }
    out
}
