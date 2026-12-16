//! The stacks of the create dialog, labelled with their parent chain.

/// The stacks as (folder, "Parent / Child" label), in tree order.
pub fn stack_labels(o: &studyfrog_store::overview::VaultOverview) -> Vec<(String, String)> {
    let title_of = |folder: &str| {
        o.stacks
            .iter()
            .find(|s| s.folder == folder)
            .map(|s| s.title.clone())
    };
    o.stacks
        .iter()
        .map(|s| {
            let mut chain = vec![s.title.clone()];
            let mut up = s.parent.clone();
            while let Some(p) = up {
                chain.push(title_of(&p).unwrap_or_else(|| p.clone()));
                up = o
                    .stacks
                    .iter()
                    .find(|x| x.folder == p)
                    .and_then(|x| x.parent.clone());
            }
            chain.reverse();
            (s.folder.clone(), chain.join(" / "))
        })
        .collect()
}
