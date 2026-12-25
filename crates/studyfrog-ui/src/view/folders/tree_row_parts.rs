//! Helper parts for folder tree rows: depth guide lines, expand chevron and kind badges.

use eframe::egui::{self, Role, Stroke, WidgetInfo};

use crate::folders_types::{EntryKind, FoldersMsg, VisibleRow};
use crate::model::ui_language::{LangState, label, label_args};
use crate::msg::Msg;
use crate::theme::palette_of;

/// Draws a vertical guide line for each level of depth before a row's label.
pub(super) fn draw_indents(depth: usize, ui: &mut egui::Ui) {
    for _ in 0..depth {
        let (rect, _) = ui.allocate_exact_size(egui::vec2(16.0, 20.0), egui::Sense::hover());
        let x = rect.left() + 8.0;
        let stroke = Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color);
        ui.painter().vline(x, rect.y_range(), stroke);
    }
}

/// Draws the button that opens or closes a folder row and sends the toggle.
pub(super) fn draw_chevron(
    lang: &LangState,
    row: &VisibleRow,
    ui: &mut egui::Ui,
    out: &mut Vec<Msg>,
) {
    let icon = if row.expanded { "v" } else { ">" };
    let btn = ui
        .small_button(icon)
        .on_hover_text(label(lang, "folders-tree-toggle-hint").into_owned());
    btn.clone().widget_info(|| {
        let a11y = label_args(
            lang,
            "folders-tree-toggle-a11y",
            &[("name", &row.display_name)],
        );
        WidgetInfo::labeled(Role::Button, true, a11y)
    });
    if btn.clicked() {
        out.push(Msg::Folders(FoldersMsg::ToggleExpand(row.rel_path.clone())));
    }
}

/// Draws the small badge of a row: S or F for stacks and folders, and PDF, IMG or the extension for files.
pub(super) fn draw_badge(lang: &LangState, row: &VisibleRow, ui: &mut egui::Ui) {
    let palette = palette_of(ui);
    if row.is_folder {
        let key = if row.is_stack {
            "folders-badge-stack"
        } else {
            "folders-badge-folder"
        };
        let color = if row.is_stack {
            palette.accent
        } else {
            palette.surface_hover
        };
        crate::view::kit::pill(ui, label(lang, key).as_ref(), color);
    } else {
        match &row.kind {
            EntryKind::Pdf => {
                crate::view::kit::pill(
                    ui,
                    label(lang, "folders-badge-pdf").as_ref(),
                    palette.accent,
                );
            }
            EntryKind::Image => {
                crate::view::kit::pill(
                    ui,
                    label(lang, "folders-badge-image").as_ref(),
                    palette.warning,
                );
            }
            EntryKind::Other(ext) => {
                let text = label_args(lang, "folders-badge-other", &[("ext", ext)]);
                crate::view::kit::pill(ui, &text, palette.text_weak);
            }
            EntryKind::Markdown | EntryKind::Folder => {}
        }
    }
}
