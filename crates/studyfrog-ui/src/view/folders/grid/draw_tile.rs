use super::*;
use crate::model::ui_language::{label_args, label_count_args};

/// Draws one folder tile with its icon and name, highlighted when selected, with the rename box while it is being renamed.
pub(in super::super) fn draw_tile(
    state: &State,
    entry: &FolderEntry,
    all: &[FolderEntry],
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    let selected = state.folders.selected.as_deref() == Some(&entry.rel_path);
    let renaming =
        state.folders.renaming.as_ref().map(|(p, _)| p.as_str()) == Some(&entry.rel_path);
    let starred = state.folders.starred.contains(&entry.rel_path);
    let label = display_name(entry);

    let fill = if selected {
        pal.surface_hover
    } else {
        egui::Color32::TRANSPARENT
    };
    let stroke = if selected {
        Stroke::new(1.5, pal.accent)
    } else {
        Stroke::new(1.0, egui::Color32::TRANSPARENT)
    };

    let frame = egui::Frame::new()
        .fill(fill)
        .stroke(stroke)
        .corner_radius(CornerRadius::same(8))
        .inner_margin(8);

    let (resp, dropped) = ui.dnd_drop_zone::<String, _>(frame, |ui| {
        ui.set_min_size(Vec2::new(TILE_W - 16.0, TILE_H - 16.0));
        ui.set_max_width(TILE_W - 16.0);
        ui.vertical_centered(|ui| {
            icons::paint_entry_icon(ui, entry, Vec2::new(56.0, 48.0));
            ui.add_space(4.0);
            if renaming {
                draw_rename_box(state, &label, ui, out);
            } else {
                let text = if starred {
                    format!("* {label}")
                } else {
                    label.clone()
                };
                ui.add(
                    egui::Label::new(RichText::new(text).color(pal.text))
                        .wrap_mode(egui::TextWrapMode::Wrap),
                );
            }
            if entry.is_folder {
                let n = child_count(all, &entry.rel_path);
                let sub = label_count_args(&state.lang, "folders-item-count", "n", n, &[]);
                ui.label(RichText::new(sub).small().color(pal.text_weak));
            }
        });
    });

    let tile_resp = resp
        .response
        .interact(egui::Sense::click_and_drag())
        .on_hover_text(&entry.rel_path);
    tile_resp
        .clone()
        .widget_info(|| WidgetInfo::labeled(Role::Button, true, label.clone()));

    if tile_resp.clicked() {
        out.push(Msg::Folders(FoldersMsg::Select(entry.rel_path.clone())));
    }
    if tile_resp.double_clicked() {
        if entry.is_folder {
            out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::OpenDir(
                entry.rel_path.clone(),
            ))));
        } else {
            out.push(Msg::Folders(FoldersMsg::Open(entry.rel_path.clone())));
        }
    }

    let row = visible_row_for(entry, &label);
    tile_resp.context_menu(|ui| {
        tree_menu::draw_menu(&row, ui, out);
    });

    if let Some(src_path) = dropped
        && entry.is_folder
        && src_path.as_str() != entry.rel_path.as_str()
    {
        out.push(Msg::Folders(FoldersMsg::AskMove((*src_path).clone())));
        out.push(Msg::Folders(FoldersMsg::SetMoveTarget(
            entry.rel_path.clone(),
        )));
        out.push(Msg::Folders(FoldersMsg::CommitMove));
    }
}

/// Draws the rename field under a tile, sending edits, committing on Enter and cancelling on Escape.
pub(in super::super) fn draw_rename_box(state: &State, label: &str, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let mut text = state
        .folders
        .renaming
        .as_ref()
        .map_or(String::new(), |(_, t)| t.clone());
    let r = ui.add(TextEdit::singleline(&mut text).desired_width(TILE_W - 24.0));
    r.clone().widget_info(|| {
        let a11y = label_args(&state.lang, "folders-tree-rename-a11y", &[("name", label)]);
        WidgetInfo::labeled(Role::TextInput, true, a11y)
    });
    if r.changed() {
        out.push(Msg::Folders(FoldersMsg::EditRename(text)));
    }
    if ui.input(|i| i.key_pressed(Key::Enter)) {
        out.push(Msg::Folders(FoldersMsg::CommitRename));
    }
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        out.push(Msg::Folders(FoldersMsg::CancelRename));
    }
}

/// Builds the visible tree row for a folder entry under the given label, shown collapsed.
pub(in super::super) fn visible_row_for(entry: &FolderEntry, label: &str) -> VisibleRow {
    VisibleRow {
        rel_path: entry.rel_path.clone(),
        display_name: label.to_owned(),
        is_folder: entry.is_folder,
        is_stack: entry.is_stack,
        depth: entry.depth,
        kind: entry.kind.clone(),
        expanded: false,
    }
}
