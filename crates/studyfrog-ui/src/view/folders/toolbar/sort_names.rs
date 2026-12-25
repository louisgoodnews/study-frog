//! Localized display names for folder sort orders.

use std::borrow::Cow;

use super::*;
use crate::model::ui_language::{LangState, label};

/// Returns the display name of a folder sort order.
pub(in super::super::super) fn sort_label(lang: &LangState, sort: SortOrder) -> Cow<'_, str> {
    let key = match sort {
        SortOrder::NameAsc => "folders-sort-name-asc",
        SortOrder::NameDesc => "folders-sort-name-desc",
        SortOrder::MtimeDesc => "folders-sort-mtime-desc",
        SortOrder::MtimeAsc => "folders-sort-mtime-asc",
        SortOrder::KindAsc => "folders-sort-kind-asc",
        SortOrder::KindDesc => "folders-sort-kind-desc",
        SortOrder::SizeDesc => "folders-sort-size-desc",
        SortOrder::SizeAsc => "folders-sort-size-asc",
    };
    label(lang, key)
}
