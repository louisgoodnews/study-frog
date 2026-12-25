use super::*;
use crate::model::ui_language::{LangState, label, label_args};

#[path = "draw_view_sort.rs"]
mod draw_view_sort;
pub(in super::super) use draw_view_sort::{draw_sort_combo, draw_view_switcher};

/// Draws the back, forward and up buttons of the folder navigation, each enabled only when it has somewhere to go.
pub(in super::super) fn draw_nav_buttons(
    lang: &LangState,
    f: &crate::folders_types::FoldersState,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let back = ui
        .add_enabled(!f.nav_back.is_empty(), egui::Button::new("<"))
        .on_hover_text(label(lang, "folders-nav-back-hint").into_owned());
    back.clone().widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            !f.nav_back.is_empty(),
            label(lang, "folders-nav-back-a11y").into_owned(),
        )
    });
    if back.clicked() {
        out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::NavBack)));
    }

    let fwd = ui
        .add_enabled(!f.nav_forward.is_empty(), egui::Button::new(">"))
        .on_hover_text(label(lang, "folders-nav-forward-hint").into_owned());
    fwd.clone().widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            !f.nav_forward.is_empty(),
            label(lang, "folders-nav-forward-a11y").into_owned(),
        )
    });
    if fwd.clicked() {
        out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::NavForward)));
    }

    let up = ui
        .add_enabled(!f.current_dir.is_empty(), egui::Button::new("^"))
        .on_hover_text(label(lang, "folders-nav-up-hint").into_owned());
    up.clone().widget_info(|| {
        WidgetInfo::labeled(
            Role::Button,
            !f.current_dir.is_empty(),
            label(lang, "folders-nav-up-a11y").into_owned(),
        )
    });
    if up.clicked() {
        out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::NavUp)));
    }
}

/// Draws the breadcrumb buttons of the current folder path, each opening its folder.
pub(in super::super) fn draw_breadcrumbs(
    lang: &LangState,
    current_dir: &str,
    weak: egui::Color32,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let crumbs = breadcrumbs(current_dir);
    let sep = "/";
    for (idx, (crumb_label, path)) in crumbs.iter().enumerate() {
        if idx > 0 {
            ui.label(RichText::new(sep).color(weak));
        }
        let active = idx + 1 == crumbs.len();
        let hint = if path.is_empty() {
            label(lang, "folders-breadcrumb-root-hint").into_owned()
        } else {
            path.clone()
        };
        let btn = ui.selectable_label(active, crumb_label).on_hover_text(hint);
        btn.clone().widget_info(|| {
            WidgetInfo::labeled(
                Role::Button,
                true,
                label_args(lang, "folders-breadcrumb-a11y", &[("name", crumb_label)]),
            )
        });
        if btn.clicked() {
            out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::OpenDir(
                path.clone(),
            ))));
        }
    }
}
