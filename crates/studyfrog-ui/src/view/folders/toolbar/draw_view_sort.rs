//! View-mode switcher and sort-order drop-down for the folder toolbar.

use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// Draws the buttons that switch the folder view between grid, list and tree.
pub(in super::super::super) fn draw_view_switcher(
    lang: &LangState,
    mode: FoldersViewMode,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    for (m, label_key, name_key) in [
        (
            FoldersViewMode::Grid,
            "folders-view-grid",
            "folders-view-grid-a11y",
        ),
        (
            FoldersViewMode::List,
            "folders-view-list",
            "folders-view-list-a11y",
        ),
        (
            FoldersViewMode::Tree,
            "folders-view-tree",
            "folders-view-tree-a11y",
        ),
    ] {
        let name = label(lang, name_key);
        let btn = ui
            .selectable_label(mode == m, label(lang, label_key).as_ref())
            .on_hover_text(label_args(
                lang,
                "folders-view-switch-hint",
                &[("view", name.as_ref())],
            ));
        btn.clone()
            .widget_info(|| WidgetInfo::labeled(Role::Button, true, name.as_ref().to_owned()));
        if btn.clicked() {
            out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::SetViewMode(m))));
        }
    }
}

/// Draws the drop-down that picks the folder sort order.
pub(in super::super::super) fn draw_sort_combo(
    lang: &LangState,
    sort: SortOrder,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let combo = ComboBox::from_id_salt("folders-sort")
        .selected_text(sort_label(lang, sort).as_ref())
        .show_ui(ui, |ui| {
            for order in [
                SortOrder::NameAsc,
                SortOrder::NameDesc,
                SortOrder::MtimeDesc,
                SortOrder::MtimeAsc,
                SortOrder::KindAsc,
                SortOrder::KindDesc,
                SortOrder::SizeDesc,
                SortOrder::SizeAsc,
            ] {
                if ui
                    .selectable_label(sort == order, sort_label(lang, order).as_ref())
                    .clicked()
                {
                    out.push(Msg::Folders(FoldersMsg::SetSort(order)));
                }
            }
        });
    combo.response.widget_info(|| {
        WidgetInfo::labeled(
            Role::ComboBox,
            true,
            label(lang, "folders-sort-order-a11y").into_owned(),
        )
    });
}
