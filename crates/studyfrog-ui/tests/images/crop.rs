//! The crop mode through `apply`: a rectangle is kept until confirm, cancel sends nothing, and confirm sends
//! the crop as the picture edit does.

use studyfrog_service::image_edit::{CropBox, EditOp};
use studyfrog_ui::effect::{Effect, EffectImport};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::{Msg, MsgImport};

const PICTURE: &str = "assets/a.png";

fn rect() -> CropBox {
    CropBox {
        x: 1,
        y: 2,
        w: 30,
        h: 40,
    }
}

fn started() -> Model {
    let mut m = Model::default();
    apply(&mut m, Msg::Import(MsgImport::CropStart(PICTURE.into())));
    m
}

#[test]
fn a_confirmed_crop_is_sent_as_a_picture_edit_and_ends_the_mode() {
    let mut m = started();
    apply(&mut m, Msg::Import(MsgImport::CropSet(Some(rect()))));
    let fx = apply(&mut m, Msg::Import(MsgImport::CropConfirm));
    assert_eq!(
        fx,
        [Effect::Import(EffectImport::EditPicture(
            PICTURE.into(),
            EditOp::Crop(rect())
        ))]
    );
    assert!(m.state.picture_edit.crop.is_none());
}

#[test]
fn confirm_without_a_rectangle_sends_nothing_and_keeps_the_mode() {
    let mut m = started();
    let fx = apply(&mut m, Msg::Import(MsgImport::CropConfirm));
    assert!(fx.is_empty());
    assert!(m.state.picture_edit.crop.is_some());
}

#[test]
fn a_drag_too_small_to_crop_clears_the_rectangle() {
    let mut m = started();
    apply(&mut m, Msg::Import(MsgImport::CropSet(Some(rect()))));
    apply(&mut m, Msg::Import(MsgImport::CropSet(None)));
    assert!(apply(&mut m, Msg::Import(MsgImport::CropConfirm)).is_empty());
}

#[test]
fn cancel_ends_the_mode_and_sends_nothing() {
    let mut m = started();
    apply(&mut m, Msg::Import(MsgImport::CropSet(Some(rect()))));
    let fx = apply(&mut m, Msg::Import(MsgImport::CropCancel));
    assert!(fx.is_empty());
    assert!(m.state.picture_edit.crop.is_none());
}
