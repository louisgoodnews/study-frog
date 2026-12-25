use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// Returns the sort arrow for a column header: an up arrow when sorted ascending, a down arrow when descending, and nothing when the column is not the sort key.
pub(in super::super) fn col_arrow(sort: SortOrder, col: SortColumn) -> &'static str {
    match (col, sort) {
        (SortColumn::Name, SortOrder::NameAsc)
        | (SortColumn::Kind, SortOrder::KindAsc)
        | (SortColumn::Size, SortOrder::SizeAsc)
        | (SortColumn::Modified, SortOrder::MtimeAsc) => " ^",
        (SortColumn::Name, SortOrder::NameDesc)
        | (SortColumn::Kind, SortOrder::KindDesc)
        | (SortColumn::Size, SortOrder::SizeDesc)
        | (SortColumn::Modified, SortOrder::MtimeDesc) => " v",
        _ => "",
    }
}

/// Draw the sortable multi-column Detailed List view.
pub fn draw(state: &State, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    let all = effective_entries(state);
    let items = visible_dir_entries(&all, &state.folders);
    let avail = ui.available_width().max(420.0);
    let kind_w = 96.0;
    let size_w = 96.0;
    let mod_w = 110.0;
    let star_w = 34.0;
    let name_w = (avail - kind_w - size_w - mod_w - star_w - 40.0).max(140.0);

    draw_header(
        &state.lang,
        state.folders.sort,
        [name_w, kind_w, size_w, mod_w],
        ui,
        out,
    );
    ui.separator();

    if items.is_empty() {
        ui.vertical_centered(|ui| {
            ui.add_space(40.0);
            ui.weak(label(&state.lang, "folders-list-empty").into_owned());
        });
        return;
    }

    ScrollArea::vertical()
        .auto_shrink([false, false])
        .show(ui, |ui| {
            for entry in &items {
                draw_row(state, entry, &all, [name_w, kind_w, size_w, mod_w], ui, out);
            }
        });
}

/// Draws the list header with the Name, Type, Size and Modified sort buttons, each showing its sort arrow.
pub(in super::super) fn draw_header(
    lang: &LangState,
    sort: SortOrder,
    widths: [f32; 4],
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let pal = palette_of(ui);
    ui.horizontal(|ui| {
        for (idx, (key, col)) in [
            ("folders-col-name", SortColumn::Name),
            ("folders-col-type", SortColumn::Kind),
            ("folders-col-size", SortColumn::Size),
            ("folders-col-modified", SortColumn::Modified),
        ]
        .into_iter()
        .enumerate()
        {
            let title = label(lang, key);
            let text = format!("{title}{}", col_arrow(sort, col));
            let header = egui::Button::new(RichText::new(text).small().color(pal.text_weak))
                .frame(false)
                .min_size(Vec2::new(widths[idx], 24.0));
            let btn = ui
                .allocate_ui_with_layout(
                    Vec2::new(widths[idx], 24.0),
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        ui.add(header).on_hover_text(label_args(
                            lang,
                            "folders-sort-by-hint",
                            &[("column", title.as_ref())],
                        ))
                    },
                )
                .inner;
            btn.clone().widget_info(|| {
                WidgetInfo::labeled(
                    Role::Button,
                    true,
                    label_args(lang, "folders-sort-by-a11y", &[("column", title.as_ref())]),
                )
            });
            if btn.clicked() {
                out.push(Msg::Folders(FoldersMsg::Browse(
                    BrowseMsg::ToggleSortColumn(col),
                )));
            }
        }
    });
}
