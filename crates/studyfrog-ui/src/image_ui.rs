//! Picture editing and adding a picture to a text area: crop, resize, annotate, and copy insertion. Pure.

mod annotate;
mod resize;
mod use_copy;

use studyfrog_service::image_edit::{CropBox, EditOp};

use crate::crop_geometry::CropEdit;
use crate::effect::{Effect, EffectImport};
use crate::image_marks_ui::AnnotateEdit;
use crate::images::{append_line, image_markdown};
use crate::modal::{CreateForm, Field, Modal};
use crate::model::ui_language::label_args;
use crate::resize_geometry::ResizeEdit;
use crate::state::{Notice, NoticeKind, State};

pub use annotate::{
    annotate_add, annotate_cancel, annotate_clear, annotate_confirm, annotate_draft,
    annotate_label, annotate_start, annotate_tool, annotate_undo,
};
pub use resize::{
    resize_cancel, resize_confirm, resize_filter, resize_height, resize_keep_aspect, resize_start,
    resize_width,
};
pub use use_copy::{picture_edited, use_edited_copy};

/// In-progress picture edits and the last edited copy ready to insert into the open item.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PictureEditState {
    /// Active crop selection, if crop mode is open.
    pub crop: Option<CropEdit>,
    /// Active resize overlay state, if resize mode is open.
    pub resize: Option<ResizeEdit>,
    /// Active annotation overlay state, if annotate mode is open.
    pub annotate: Option<AnnotateEdit>,
    /// Last `(old_rel, new_rel)` saved while an item editor was open.
    pub pending_edited_picture: Option<(String, String)>,
}

/// The text area a picture is for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImageTarget {
    /// A text area of the open item, by index.
    Item(usize),
    /// A text area of the Create dialog.
    Create(Field),
}

/// What a finished "add a picture" gives back: its vault path, or nothing when the user cancelled.
pub type Added = Result<Option<String>, String>;

/// The user asked to add a picture.
pub fn pick(target: ImageTarget) -> Vec<Effect> {
    vec![Effect::Import(EffectImport::AddImage(target))]
}

/// Appends the image markdown for the relative path to the given text.
fn insert_into(text: &str, rel: &str) -> String {
    append_line(text, &image_markdown(rel))
}

/// Inserts an image into the answer or text field of the create form, leaving the other fields unchanged.
fn into_create(form: CreateForm, field: Field, rel: &str) -> CreateForm {
    match field {
        Field::Text => CreateForm {
            text: insert_into(&form.text, rel),
            ..form
        },
        Field::Answer => CreateForm {
            answer: insert_into(&form.answer, rel),
            ..form
        },
        _ => form,
    }
}

/// The picture was copied (or the user cancelled, or it failed).
pub fn added(state: &mut State, target: ImageTarget, result: Added) -> Vec<Effect> {
    let rel = match result {
        Ok(Some(rel)) => rel,
        Ok(None) => return Vec::new(),
        Err(e) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: label_args(&state.lang, "picture-add-failed", &[("error", &e)]),
            });
            return Vec::new();
        }
    };
    match target {
        ImageTarget::Item(i) => {
            if let Some(f) = state.editor.as_mut().and_then(|e| e.form.fields.get_mut(i)) {
                f.text = insert_into(&f.text, &rel);
            }
        }
        ImageTarget::Create(field) => {
            if let Some(Modal::Create(form)) = state.modal.take() {
                state.modal = Some(Modal::Create(into_create(form, field, &rel)));
            }
        }
    }
    Vec::new()
}

/// The user asked for an edited copy of a vault picture (a turn, crop, or resize); made by the effect.
pub fn edit_copy(path: String, op: EditOp) -> Vec<Effect> {
    vec![Effect::Import(EffectImport::EditPicture(path, op))]
}

/// The user asked to crop a vault picture: crop mode starts on it, clearing other active picture modes.
pub fn crop_start(state: &mut State, path: String) -> Vec<Effect> {
    state.picture_edit.resize = None;
    state.picture_edit.annotate = None;
    state.picture_edit.crop = Some(CropEdit { path, rect: None });
    Vec::new()
}

/// The drag over the cropped picture gave this rectangle, or none when it is too small.
pub fn crop_set(state: &mut State, rect: Option<CropBox>) -> Vec<Effect> {
    if let Some(edit) = state.picture_edit.crop.as_mut() {
        edit.rect = rect;
    }
    Vec::new()
}

/// The user cancelled the crop: the crop mode ends and nothing is made.
pub fn crop_cancel(state: &mut State) -> Vec<Effect> {
    state.picture_edit.crop = None;
    Vec::new()
}

/// The user confirmed the crop: the crop mode ends and the crop goes to the edit effect.
pub fn crop_confirm(state: &mut State) -> Vec<Effect> {
    let Some(CropEdit {
        path,
        rect: Some(rect),
    }) = state.picture_edit.crop.clone()
    else {
        return Vec::new();
    };
    state.picture_edit.crop = None;
    edit_copy(path, EditOp::Crop(rect))
}
