use super::*;

/// Draws one row of the folder list with its columns, its selection and its rename field, and accepts drops onto folders.
pub(in crate::view::folders::list) fn draw_row(
    state: &State,
    entry: &FolderEntry,
    all: &[FolderEntry],
    widths: [f32; 4],
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let now_ms = state.home.as_ref().map_or(0, |h| h.now_ms);
    let pal = palette_of(ui);
    let selected = state.folders.selected.as_deref() == Some(&entry.rel_path);
    let renaming =
        state.folders.renaming.as_ref().map(|(p, _)| p.as_str()) == Some(&entry.rel_path);
    let starred = state.folders.starred.contains(&entry.rel_path);
    let label = display_name(entry);

    let frame = egui::Frame::new()
        .fill(if selected {
            pal.surface_hover
        } else {
            egui::Color32::TRANSPARENT
        })
        .corner_radius(CornerRadius::same(6))
        .inner_margin(egui::Margin::symmetric(6, 4));

    let (resp, dropped) = ui.dnd_drop_zone::<String, _>(frame, |ui| {
        ui.horizontal(|ui| {
            // Name column
            ui.allocate_ui_with_layout(
                Vec2::new(widths[0], 24.0),
                egui::Layout::left_to_right(egui::Align::Center),
                |ui| {
                    icons::paint_entry_icon(ui, entry, Vec2::new(20.0, 18.0));
                    if renaming {
                        draw_rename_box(state, &label, ui, out);
                    } else {
                        let name_resp = ui.selectable_label(selected, &label);
                        name_resp
                            .clone()
                            .widget_info(|| WidgetInfo::labeled(Role::Button, true, label.clone()));
                        if name_resp.clicked() {
                            out.push(Msg::Folders(FoldersMsg::Select(entry.rel_path.clone())));
                        }
                        if name_resp.double_clicked() {
                            open_or_enter(entry, out);
                        }
                        let row = visible_row_for(entry, &label);
                        name_resp.context_menu(|ui| tree_menu::draw_menu(&row, ui, out));
                    }
                },
            );

            // Type column
            ui.add_sized(
                Vec2::new(widths[1], 24.0),
                egui::Label::new(RichText::new(kind_label(entry)).color(pal.text_weak)),
            );

            // Size / Items column
            let size_text = if entry.is_folder {
                let n = child_count(all, &entry.rel_path);
                if n == 1 {
                    "1 item".to_owned()
                } else {
                    format!("{n} items")
                }
            } else {
                format_size(entry.size_bytes)
            };
            ui.add_sized(
                Vec2::new(widths[2], 24.0),
                egui::Label::new(RichText::new(size_text).color(pal.text_weak)),
            );

            // Modified column
            ui.add_sized(
                Vec2::new(widths[3], 24.0),
                egui::Label::new(
                    RichText::new(format_modified(entry.mtime_ns, now_ms)).color(pal.text_weak),
                ),
            );

            // Star column
            let star_glyph = if starred { "*" } else { "-" };
            let star_btn = ui
                .button(RichText::new(star_glyph).color(if starred {
                    pal.warning
                } else {
                    pal.text_weak
                }))
                .on_hover_text("Star or unstar this item.");
            star_btn
                .clone()
                .widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Star {label}")));
            if star_btn.clicked() {
                out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::ToggleStar(
                    entry.rel_path.clone(),
                ))));
            }
        });
    });

    if resp.response.clicked() {
        out.push(Msg::Folders(FoldersMsg::Select(entry.rel_path.clone())));
    }
    if resp.response.double_clicked() {
        open_or_enter(entry, out);
    }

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

/// Opens a folder by browsing into it, or opens a file.
pub(in crate::view::folders::list) fn open_or_enter(entry: &FolderEntry, out: &mut Vec<Msg>) {
    if entry.is_folder {
        out.push(Msg::Folders(FoldersMsg::Browse(BrowseMsg::OpenDir(
            entry.rel_path.clone(),
        ))));
    } else {
        out.push(Msg::Folders(FoldersMsg::Open(entry.rel_path.clone())));
    }
}
