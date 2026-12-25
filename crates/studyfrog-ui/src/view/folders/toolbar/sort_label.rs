use super::*;
use crate::model::ui_language::label;

#[path = "sort_names.rs"]
mod sort_names;
pub(in super::super) use sort_names::sort_label;

/// Draw the Nautilus-style navigation, breadcrumb, view-switcher and action toolbar.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let pal = palette_of(ui);
    let f = &state.folders;
    let lang = &state.lang;

    // Row 1: Navigation, Breadcrumb path bar, inline filter, and View Switcher
    ui.horizontal_wrapped(|ui| {
        draw_nav_buttons(lang, f, ui, out);
        ui.separator();
        draw_breadcrumbs(lang, &f.current_dir, pal.text_weak, ui, out);
        ui.separator();

        let mut query = f.filter.clone();
        let edit = ui.add(
            TextEdit::singleline(&mut query)
                .desired_width(140.0)
                .hint_text(label(lang, "folders-filter-hint").into_owned()),
        );
        edit.clone().widget_info(|| {
            WidgetInfo::labeled(
                Role::TextInput,
                true,
                label(lang, "folders-filter-a11y").into_owned(),
            )
        });
        if edit.changed() {
            out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::SetFilter(
                query,
            ))));
        }

        ui.separator();
        draw_view_switcher(lang, f.view_mode, ui, out);
    });

    ui.add_space(6.0);

    // Row 2: Create actions, Sort order, Folders-first, Starred filter, and Tree Expand/Collapse
    ui.horizontal_wrapped(|ui| {
        let note_btn = ui
            .button(label(lang, "folders-new-note-btn").as_ref())
            .on_hover_text(label(lang, "folders-new-note-hint").into_owned());
        note_btn.clone().widget_info(|| {
            WidgetInfo::labeled(
                Role::Button,
                true,
                label(lang, "folders-new-note-a11y").into_owned(),
            )
        });
        if note_btn.clicked() {
            out.push(Msg::Folders(FoldersMsg::StartNewNote));
        }

        let folder_btn = ui
            .button(label(lang, "folders-new-folder-btn").as_ref())
            .on_hover_text(label(lang, "folders-new-folder-hint").into_owned());
        folder_btn.clone().widget_info(|| {
            WidgetInfo::labeled(
                Role::Button,
                true,
                label(lang, "folders-new-folder-a11y").into_owned(),
            )
        });
        if folder_btn.clicked() {
            out.push(Msg::Folders(FoldersMsg::StartNewFolder));
        }

        ui.separator();
        draw_sort_combo(lang, f.sort, ui, out);

        let ff_text = label(lang, "folders-first-btn");
        let ff_btn = ui
            .selectable_label(!f.folders_mixed, ff_text.as_ref())
            .on_hover_text(label(lang, "folders-first-hint").into_owned());
        ff_btn
            .clone()
            .widget_info(|| WidgetInfo::labeled(Role::Button, true, ff_text.as_ref().to_owned()));
        if ff_btn.clicked() {
            out.push(Msg::Folders(FoldersMsg::Browse(
                BrowseMsg::ToggleFoldersFirst,
            )));
        }

        let star_btn = ui
            .selectable_label(
                f.show_starred_only,
                label(lang, "folders-starred-btn").as_ref(),
            )
            .on_hover_text(label(lang, "folders-starred-hint").into_owned());
        star_btn.clone().widget_info(|| {
            WidgetInfo::labeled(
                Role::Button,
                true,
                label(lang, "folders-starred-a11y").into_owned(),
            )
        });
        if star_btn.clicked() {
            out.push(Msg::Folders(FoldersMsg::Browse(
                BrowseMsg::ToggleStarredOnly,
            )));
        }

        if f.view_mode == FoldersViewMode::Tree {
            ui.separator();
            let expand_btn = ui
                .button(label(lang, "folders-expand-btn").as_ref())
                .on_hover_text(label(lang, "folders-expand-hint").into_owned());
            expand_btn.clone().widget_info(|| {
                WidgetInfo::labeled(
                    Role::Button,
                    true,
                    label(lang, "folders-expand-a11y").into_owned(),
                )
            });
            if expand_btn.clicked() {
                out.push(Msg::Folders(FoldersMsg::ExpandAll));
            }

            let collapse_btn = ui
                .button(label(lang, "folders-collapse-btn").as_ref())
                .on_hover_text(label(lang, "folders-collapse-hint").into_owned());
            collapse_btn.clone().widget_info(|| {
                WidgetInfo::labeled(
                    Role::Button,
                    true,
                    label(lang, "folders-collapse-a11y").into_owned(),
                )
            });
            if collapse_btn.clicked() {
                out.push(Msg::Folders(FoldersMsg::CollapseAll));
            }
        }
    });
}
