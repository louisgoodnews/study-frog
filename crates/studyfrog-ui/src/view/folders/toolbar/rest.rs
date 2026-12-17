use super::*;

/// Draws the back, forward and up buttons of the folder navigation, each enabled only when it has somewhere to go.
pub(in crate::view::folders::toolbar) fn draw_nav_buttons(
    f: &crate::folders_types::FoldersState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let back = ui
        .add_enabled(!f.nav_back.is_empty(), egui::Button::new("<"))
        .on_hover_text("Go back to previous folder.");
    back.clone()
        .widget_info(|| WidgetInfo::labeled(Role::Button, !f.nav_back.is_empty(), "Folder back"));
    if back.clicked() {
        out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::NavBack)));
    }

    let fwd = ui
        .add_enabled(!f.nav_forward.is_empty(), egui::Button::new(">"))
        .on_hover_text("Go forward to next folder.");
    fwd.clone().widget_info(|| {
        WidgetInfo::labeled(Role::Button, !f.nav_forward.is_empty(), "Folder forward")
    });
    if fwd.clicked() {
        out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::NavForward)));
    }

    let up = ui
        .add_enabled(!f.current_dir.is_empty(), egui::Button::new("^"))
        .on_hover_text("Go up to parent folder.");
    up.clone()
        .widget_info(|| WidgetInfo::labeled(Role::Button, !f.current_dir.is_empty(), "Folder up"));
    if up.clicked() {
        out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::NavUp)));
    }
}

/// Draws the breadcrumb buttons of the current folder path, each opening its folder.
pub(in crate::view::folders::toolbar) fn draw_breadcrumbs(
    current_dir: &str,
    weak: egui::Color32,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let crumbs = breadcrumbs(current_dir);
    for (idx, (label, path)) in crumbs.iter().enumerate() {
        if idx > 0 {
            ui.label(RichText::new("/").color(weak));
        }
        let active = idx + 1 == crumbs.len();
        let btn = ui
            .selectable_label(active, label)
            .on_hover_text(if path.is_empty() {
                "Go to vault root."
            } else {
                path.as_str()
            });
        btn.clone()
            .widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Path {label}")));
        if btn.clicked() {
            out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::OpenDir(
                path.clone(),
            ))));
        }
    }
}

/// Draws the buttons that switch the folder view between grid, list and tree.
pub(in crate::view::folders::toolbar) fn draw_view_switcher(
    mode: FoldersViewMode,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    for (m, label, name) in [
        (FoldersViewMode::Grid, "Grid", "Grid view"),
        (FoldersViewMode::List, "List", "List view"),
        (FoldersViewMode::Tree, "Tree", "Tree view"),
    ] {
        let btn = ui
            .selectable_label(mode == m, label)
            .on_hover_text(format!("Switch to {name}."));
        btn.clone()
            .widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
        if btn.clicked() {
            out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::SetViewMode(m))));
        }
    }
}

/// Draws the drop-down that picks the folder sort order.
pub(in crate::view::folders::toolbar) fn draw_sort_combo(
    sort: SortOrder,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let combo = ComboBox::from_id_salt("folders-sort")
        .selected_text(sort_label(sort))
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
                    .selectable_label(sort == order, sort_label(order))
                    .clicked()
                {
                    out.push(Msg::Folders(FoldersMsg::SetSort(order)));
                }
            }
        });
    combo
        .response
        .widget_info(|| WidgetInfo::labeled(Role::ComboBox, true, "Sort order"));
}
