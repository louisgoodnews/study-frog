//! The pictures section of the PDF extract panel: choose the pictures of the PDF to keep.
use super::*;
use crate::model::ui_language::{LangState, label, label_args};

/// Draws the Pictures section of the PDF extract panel: buttons to save the page pictures and to take a region snapshot, and one occlusion card button per picture.
pub(super) fn pictures(view: &PdfView, lang: &LangState, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.separator();
    ui.strong(label(lang, "ui-pdf-pictures-heading"));
    ui.horizontal_wrapped(|ui| {
        if ui
            .button(label(lang, "ui-pdf-pictures-save"))
            .on_hover_text(label(lang, "ui-pdf-pictures-save-hint"))
            .clicked()
        {
            send(out, ExtractMsg::SavePictures);
        }
        let snap = egui::Button::selectable(
            view.extract.snapshot_mode,
            label(lang, "ui-pdf-pictures-snapshot"),
        );
        if ui
            .add(snap)
            .on_hover_text(label(lang, "ui-pdf-pictures-snapshot-hint"))
            .clicked()
        {
            send(out, ExtractMsg::ToggleSnapshot);
        }
    });
    for p in &view.extract.pictures {
        ui.horizontal(|ui| {
            ui.label(p);
            let make = crate::recall_types::RecallMsg::OcclusionCard(
                view.extract.folder.clone(),
                p.clone(),
            );
            if ui
                .small_button(label_args(
                    lang,
                    "ui-pdf-pictures-occlusion",
                    &[("path", p)],
                ))
                .on_hover_text(label(lang, "ui-pdf-pictures-occlusion-hint"))
                .clicked()
            {
                out.push(Msg::Recall(make));
            }
            if ui
                .small_button(label(lang, "ui-pdf-pictures-copy-md"))
                .on_hover_text(label(lang, "ui-pdf-pictures-copy-md-hint"))
                .clicked()
            {
                let name = p.rsplit('/').next().unwrap_or(p);
                ui.ctx().copy_text(format!(
                    "![{}]({p})",
                    name.rsplit_once('.').map_or(name, |(s, _)| s)
                ));
            }
        });
    }
    let mut include = view.extract.include_pictures;
    let none = view.extract.pictures.is_empty();
    ui.add_enabled(
        !none,
        egui::Checkbox::new(&mut include, label(lang, "ui-pdf-pictures-include")),
    );
    if include != view.extract.include_pictures {
        send(out, ExtractMsg::IncludePictures(include));
    }
}
