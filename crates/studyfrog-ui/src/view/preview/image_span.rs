//! Image span rendering in Markdown previews, with context menu and keyboard edit trigger (EPIC-094).

use eframe::egui;
use studyfrog_md::blocks::Span;

use super::pdf_link;
use crate::msg::Msg;
use crate::view::crop_view;
use crate::view::image::{draw_image, is_vault_picture, picture_menu, placeholder, rotate_keys};

/// Renders an image or PDF-link span inside a preview paragraph.
pub(super) fn draw(ui: &mut egui::Ui, span: &Span, path: &str, out: &mut Vec<Msg>) {
    if let Some((p, page)) = crate::pdf_link::pdf_target(path) {
        let name = if span.text.is_empty() { &p } else { &span.text };
        let page_s = (page + 1).to_string();
        let label = crate::view::help::tr_args(
            "ui-editor-preview-pdf-label",
            &[("name", name), ("page", &page_s)],
        );
        pdf_link(ui, egui::RichText::new(label), (p.clone(), page), out);
        return;
    }
    let shown = draw_image(ui, &span.text, path);
    shown.context_menu(|ui| picture_menu(ui, path, out));
    if is_vault_picture(ui, path) {
        let menu = ui
            .menu_button(placeholder("picture-edit-actions", &[]), |ui| {
                picture_menu(ui, path, out);
            })
            .response
            .on_hover_text(placeholder("picture-edit-actions-hint", &[]));
        if menu.has_focus() {
            rotate_keys(ui, path, out);
        }
    }
    crop_view::crop_on(ui, path, &shown, out);
}
