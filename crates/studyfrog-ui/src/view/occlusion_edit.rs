//! The image occlusion editor on a card's page (STORY-0109): drag on the picture to draw a mask, drag a
//! mask to move it, drag its corner to resize it, click it to select it and give it a label or delete it.
//! Each finished gesture is one edit of the card, saved like any other.
use crate::msg::MsgEditor;

use eframe::egui::{self, Id, Pos2, RichText};
use studyfrog_md::doc::Doc;
use studyfrog_md::occlusion::{Occlusion, OcclusionMode, images_in};

use crate::editor::Editor;
use crate::msg::{EditAction, Msg};
use crate::occlusion_ui::{relabel, remove};

/// Pushes an edit that sets the occlusion of the item, or clears it when none is given.
fn set(out: &mut Vec<Msg>, o: Option<Occlusion>) {
    out.push(Msg::Editor(MsgEditor::Edit(EditAction::Occlusion(o))));
}

mod canvas;
use canvas::canvas;

/// Converts a point on the picture into fractions of the picture's width and height, measured from its top left corner.
fn unit(frame: egui::Rect, p: Pos2) -> (f32, f32) {
    (
        (p.x - frame.min.x) / frame.width(),
        (p.y - frame.min.y) / frame.height(),
    )
}

/// The section, for a card whose front shows a picture or that has masks already.
pub fn section(e: &Editor, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    if !matches!(e.doc, Doc::Card(_)) {
        return;
    }
    let front = e.form.fields.first().map_or("", |f| f.text.as_str());
    let Some(o) = &e.form.occlusion else {
        if let Some(image) = images_in(front).into_iter().next() {
            let make = "Make this an image occlusion card";
            if ui
                .button(make)
                .on_hover_text("Hide parts of the picture and ask for them one by one")
                .clicked()
            {
                set(
                    out,
                    Some(Occlusion {
                        image,
                        mode: OcclusionMode::HideAll,
                        masks: Vec::new(),
                    }),
                );
            }
        }
        return;
    };
    ui.label(RichText::new("Image occlusion").strong());
    ui.weak("Drag on the picture to hide a part; drag a box to move it, its lower right corner to resize it.");
    ui.horizontal_wrapped(|ui| {
        for (mode, name) in [
            (OcclusionMode::HideAll, "Hide all, guess one"),
            (OcclusionMode::HideOne, "Hide one, guess one"),
        ] {
            if ui.radio(o.mode == mode, name).clicked() && o.mode != mode {
                set(out, Some(Occlusion { mode, ..o.clone() }));
            }
        }
        if ui
            .button("Stop using occlusion")
            .on_hover_text("Stops using the picture mask for this card.")
            .clicked()
        {
            set(out, None);
        }
    });
    let id = ui.make_persistent_id(("occlusion", e.uid.0));
    canvas(o, id, ui, out);
    selected_row(o, id, ui, out);
}

/// Draws the row for the selected mask: how many masks there are, a label field and a button that deletes the selected mask.
fn selected_row(o: &Occlusion, id: Id, ui: &mut egui::Ui, out: &mut Vec<Msg>) {
    ui.weak(format!(
        "{} mask(s). Click one to label or delete it.",
        o.masks.len()
    ));
    let Some(i) = ui
        .data(|d| d.get_temp::<usize>(id.with("selected")))
        .filter(|i| *i < o.masks.len())
    else {
        return;
    };
    ui.horizontal(|ui| {
        let label = ui.label(format!("Label of mask {}", i + 1));
        let mut text = o.masks[i].label.clone();
        let edit = egui::TextEdit::singleline(&mut text).hint_text("what it hides");
        if ui.add(edit).labelled_by(label.id).changed() {
            set(out, Some(relabel(o, i, &text)));
        }
        if ui
            .button(format!("Delete mask {}", i + 1))
            .on_hover_text("Deletes this picture mask.")
            .clicked()
        {
            ui.data_mut(|d| d.remove::<usize>(id.with("selected")));
            set(out, Some(remove(o, i)));
        }
    });
}
