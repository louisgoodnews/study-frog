//! Resize mode handlers for vault pictures (EPIC-094 slice 3). Pure.

use studyfrog_service::image_edit::{EditOp, Resample};

use super::edit_copy;
use crate::effect::Effect;
use crate::resize_geometry::{new_resize, parsed_dimensions};
use crate::state::State;

/// Starts resize mode on `path` with optional known pixel size, clearing other picture edit modes.
pub fn resize_start(state: &mut State, path: String, source_size: Option<[u32; 2]>) -> Vec<Effect> {
    state.picture_edit.crop = None;
    state.picture_edit.annotate = None;
    state.picture_edit.resize = Some(new_resize(path, source_size));
    Vec::new()
}

/// Updates the width text in resize mode.
pub fn resize_width(state: &mut State, width: String) -> Vec<Effect> {
    if let Some(edit) = state.picture_edit.resize.as_mut() {
        edit.width = width;
    }
    Vec::new()
}

/// Updates the height text in resize mode.
pub fn resize_height(state: &mut State, height: String) -> Vec<Effect> {
    if let Some(edit) = state.picture_edit.resize.as_mut() {
        edit.height = height;
    }
    Vec::new()
}

/// Toggles aspect-ratio preservation in resize mode.
pub fn resize_keep_aspect(state: &mut State, keep_aspect: bool) -> Vec<Effect> {
    if let Some(edit) = state.picture_edit.resize.as_mut() {
        edit.keep_aspect = keep_aspect;
    }
    Vec::new()
}

/// Selects the resampling filter in resize mode.
pub fn resize_filter(state: &mut State, filter: Resample) -> Vec<Effect> {
    if let Some(edit) = state.picture_edit.resize.as_mut() {
        edit.filter = filter;
    }
    Vec::new()
}

/// Confirms resize when dimensions are valid, ending resize mode and queuing [`EditOp::Resize`].
pub fn resize_confirm(state: &mut State) -> Vec<Effect> {
    let Some(edit) = state.picture_edit.resize.as_ref() else {
        return Vec::new();
    };
    let Some((width, height)) = parsed_dimensions(edit) else {
        return Vec::new();
    };
    let path = edit.path.clone();
    let op = EditOp::Resize {
        width,
        height,
        keep_aspect: edit.keep_aspect,
        filter: edit.filter,
    };
    state.picture_edit.resize = None;
    edit_copy(path, op)
}

/// Cancels resize mode without saving.
pub fn resize_cancel(state: &mut State) -> Vec<Effect> {
    state.picture_edit.resize = None;
    Vec::new()
}
