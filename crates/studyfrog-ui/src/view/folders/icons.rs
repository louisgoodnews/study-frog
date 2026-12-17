//! Vector-drawn Nautilus/Thunar-style icons for the Folders view (EPIC-074).
mod rest;
use rest::*;

use eframe::egui::{self, Align2, CornerRadius, FontId, Pos2, Rect, Stroke, Vec2, pos2};

use crate::folders_types::{EntryKind, FolderEntry};
use crate::theme::{Palette, palette_of};

/// Paint a recognizable folder or file icon scaled to `size`.
pub fn paint_entry_icon(ui: &mut egui::Ui, entry: &FolderEntry, size: Vec2) -> Rect {
    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
    let pal = palette_of(ui);
    let painter = ui.painter();

    if entry.is_folder {
        paint_folder(painter, rect, entry.is_stack, &pal);
    } else {
        paint_file(painter, rect, &entry.kind, &pal);
    }
    rect
}

/// Paints the folder or stack icon into the given rectangle, in its palette colours.
fn paint_folder(painter: &egui::Painter, rect: Rect, is_stack: bool, pal: &Palette) {
    let fill = if is_stack {
        pal.accent
    } else {
        pal.surface_hover
    };
    let tab_fill = if is_stack {
        pal.accent.gamma_multiply(0.85)
    } else {
        pal.border
    };
    let w = rect.width();
    let h = rect.height();

    // Folder back tab
    let tab = Rect::from_min_max(
        pos2(rect.left() + w * 0.06, rect.top() + h * 0.12),
        pos2(rect.left() + w * 0.48, rect.top() + h * 0.36),
    );
    painter.rect_filled(
        tab,
        CornerRadius::same((w * 0.08).clamp(2.0, 6.0) as u8),
        tab_fill,
    );

    // Folder main body
    let body = Rect::from_min_max(
        pos2(rect.left() + w * 0.06, rect.top() + h * 0.24),
        pos2(rect.right() - w * 0.06, rect.bottom() - h * 0.10),
    );
    let r = (w * 0.10).clamp(2.0, 8.0) as u8;
    painter.rect_filled(body, CornerRadius::same(r), fill);
    painter.rect_stroke(
        body,
        CornerRadius::same(r),
        Stroke::new(1.0, pal.border),
        egui::StrokeKind::Inside,
    );

    if is_stack && w >= 28.0 {
        painter.text(
            body.center(),
            Align2::CENTER_CENTER,
            "S",
            FontId::proportional((h * 0.32).clamp(9.0, 18.0)),
            pal.text,
        );
    }
}
