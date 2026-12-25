//! Import messages: images pasted or picked into an item, and whole files imported into a vault.

use crate::effect::Effect;
use crate::image_ui;
use crate::msg::{Msg, MsgImport};
use crate::state::State;

/// Routes an import message to picture editing/import or file import.
pub(super) fn import_group(state: &mut State, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Import(MsgImport::PickImage(t)) => image_ui::pick(t),
        Msg::Import(MsgImport::ImageAdded(t, r)) => image_ui::added(state, t, r),
        Msg::Import(MsgImport::EditPicture(path, op)) => image_ui::edit_copy(path, op),
        Msg::Import(MsgImport::CropStart(path)) => image_ui::crop_start(state, path),
        Msg::Import(MsgImport::CropSet(rect)) => image_ui::crop_set(state, rect),
        Msg::Import(MsgImport::CropConfirm) => image_ui::crop_confirm(state),
        Msg::Import(MsgImport::CropCancel) => image_ui::crop_cancel(state),
        Msg::Import(MsgImport::ResizeStart(p, sz)) => image_ui::resize_start(state, p, sz),
        Msg::Import(MsgImport::ResizeWidth(w)) => image_ui::resize_width(state, w),
        Msg::Import(MsgImport::ResizeHeight(h)) => image_ui::resize_height(state, h),
        Msg::Import(MsgImport::ResizeKeepAspect(on)) => image_ui::resize_keep_aspect(state, on),
        Msg::Import(MsgImport::ResizeFilter(f)) => image_ui::resize_filter(state, f),
        Msg::Import(MsgImport::ResizeConfirm) => image_ui::resize_confirm(state),
        Msg::Import(MsgImport::ResizeCancel) => image_ui::resize_cancel(state),
        Msg::Import(MsgImport::AnnotateStart(p)) => image_ui::annotate_start(state, p),
        Msg::Import(MsgImport::AnnotateTool(t)) => image_ui::annotate_tool(state, t),
        Msg::Import(MsgImport::AnnotateLabel(s)) => image_ui::annotate_label(state, s),
        Msg::Import(MsgImport::AnnotateDraft(p)) => image_ui::annotate_draft(state, p),
        Msg::Import(MsgImport::AnnotateAdd(m)) => image_ui::annotate_add(state, m),
        Msg::Import(MsgImport::AnnotateUndo) => image_ui::annotate_undo(state),
        Msg::Import(MsgImport::AnnotateClear) => image_ui::annotate_clear(state),
        Msg::Import(MsgImport::AnnotateConfirm) => image_ui::annotate_confirm(state),
        Msg::Import(MsgImport::AnnotateCancel) => image_ui::annotate_cancel(state),
        Msg::Import(MsgImport::UseEditedCopy) => image_ui::use_edited_copy(state),
        Msg::Import(MsgImport::PictureEdited(old_rel, r)) => {
            image_ui::picture_edited(state, old_rel, r)
        }
        Msg::Import(
            m @ (MsgImport::ImportPathEdited(_)
            | MsgImport::BrowseImportClicked
            | MsgImport::ImportFilePicked(_)
            | MsgImport::ImportClicked
            | MsgImport::Imported(_)),
        ) => crate::import_ui::update(state, Msg::Import(m)),
        _ => unreachable!("the router sends only this group's messages here"),
    }
}
