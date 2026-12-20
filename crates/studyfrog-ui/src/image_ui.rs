//! Adding a picture to a text area: choose the file, copy it into the vault, put the Markdown for it at
//! the end of the text. Pure.
use crate::effect::EffectImport;

use studyfrog_service::image_edit::{CropBox, EditOp};

use crate::crop_geometry::CropEdit;

use crate::effect::Effect;
use crate::images::{append_line, image_markdown};
use crate::modal::{CreateForm, Field, Modal};
use crate::state::{Notice, NoticeKind, State};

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
            let notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("Could not add the picture: {e}"),
            });
            state.notice = notice;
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

/// The user asked for an edited copy of a vault picture (a turn or a crop); the copy is made by the effect.
pub fn edit_copy(path: String, op: EditOp) -> Vec<Effect> {
    vec![Effect::Import(EffectImport::EditPicture(path, op))]
}

/// The user asked to crop a vault picture: the crop mode starts on it, with no rectangle yet.
pub fn crop_start(state: &mut State, path: String) -> Vec<Effect> {
    state.crop = Some(CropEdit { path, rect: None });
    Vec::new()
}

/// The drag over the cropped picture gave this rectangle, or none when it is too small.
pub fn crop_set(state: &mut State, rect: Option<CropBox>) -> Vec<Effect> {
    if let Some(edit) = state.crop.as_mut() {
        edit.rect = rect;
    }
    Vec::new()
}

/// The user cancelled the crop: the crop mode ends and nothing is made.
pub fn crop_cancel(state: &mut State) -> Vec<Effect> {
    state.crop = None;
    Vec::new()
}

/// The user confirmed the crop: the crop mode ends and the crop goes to the same effect as a turn. Without
/// a rectangle nothing happens, and the mode stays on.
pub fn crop_confirm(state: &mut State) -> Vec<Effect> {
    let Some(CropEdit {
        path,
        rect: Some(rect),
    }) = state.crop.clone()
    else {
        return Vec::new();
    };
    state.crop = None;
    edit_copy(path, EditOp::Crop(rect))
}

/// The edited copy was made (or it failed). Both outcomes go to the notice line; the notice holds the
/// new vault path or the error text. Wording the notice needs the catalogue, which this layer does not have.
pub fn rotated(state: &mut State, result: Result<String, String>) -> Vec<Effect> {
    state.notice = Some(match result {
        Ok(rel) => Notice {
            kind: NoticeKind::Info,
            text: rel,
        },
        Err(e) => Notice {
            kind: NoticeKind::Error,
            text: e,
        },
    });
    Vec::new()
}
