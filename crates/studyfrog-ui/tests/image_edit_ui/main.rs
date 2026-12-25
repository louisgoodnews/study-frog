#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)]
//! UI and keyboard usability tests for EPIC-094 slices 3–5: resize, annotate, UseEditedCopy,
//! accessible picture actions button, and keyboard shortcuts.

#[path = "../common/mod.rs"]
mod common;
mod harness;
mod keyboard;

use studyfrog_service::image_edit::{EditOp, Resample};
use studyfrog_service::image_marks::{Mark, Point};
use studyfrog_ui::effect::{Effect, EffectImport};
use studyfrog_ui::image_marks_ui::MarkTool;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::{Msg, MsgImport};

#[test]
fn resize_annotate_and_use_edited_copy_update_state_and_preview() {
    let mut m = harness::note_with_picture("/v", "assets/a.png");
    apply(
        &mut m,
        Msg::Import(MsgImport::ResizeStart(
            "assets/a.png".into(),
            Some([800, 600]),
        )),
    );
    apply(&mut m, Msg::Import(MsgImport::ResizeWidth("400".into())));
    apply(&mut m, Msg::Import(MsgImport::ResizeHeight("300".into())));
    apply(
        &mut m,
        Msg::Import(MsgImport::ResizeFilter(Resample::Nearest)),
    );
    let fx = apply(&mut m, Msg::Import(MsgImport::ResizeConfirm));
    assert_eq!(
        fx,
        [Effect::Import(EffectImport::EditPicture(
            "assets/a.png".into(),
            EditOp::Resize {
                width: 400,
                height: 300,
                keep_aspect: true,
                filter: Resample::Nearest,
            }
        ))]
    );
    apply(
        &mut m,
        Msg::Import(MsgImport::AnnotateStart("assets/a.png".into())),
    );
    apply(
        &mut m,
        Msg::Import(MsgImport::AnnotateTool(MarkTool::Arrow)),
    );
    let mark = Mark::Arrow {
        from: Point { x: 0.1, y: 0.1 },
        to: Point { x: 0.5, y: 0.5 },
    };
    apply(&mut m, Msg::Import(MsgImport::AnnotateAdd(mark.clone())));
    let fx = apply(&mut m, Msg::Import(MsgImport::AnnotateConfirm));
    assert_eq!(
        fx,
        [Effect::Import(EffectImport::AnnotatePicture(
            "assets/a.png".into(),
            vec![mark]
        ))]
    );
    apply(
        &mut m,
        Msg::Import(MsgImport::PictureEdited(
            "assets/a.png".into(),
            Ok("assets/a-marked-12345678.png".into()),
        )),
    );
    assert_eq!(
        m.state.picture_edit.pending_edited_picture,
        Some(("assets/a.png".into(), "assets/a-marked-12345678.png".into()))
    );
    apply(&mut m, Msg::Import(MsgImport::UseEditedCopy));
    let editor = m.state.editor.as_ref().unwrap();
    assert!(
        editor.form.fields[0]
            .text
            .contains("assets/a-marked-12345678.png")
    );
    assert!(format!("{:?}", editor.previews[0]).contains("assets/a-marked-12345678.png"));
    assert!(m.state.picture_edit.pending_edited_picture.is_none());
}

#[test]
fn picture_edited_without_open_editor_leaves_pending_copy_empty() {
    let mut m = harness::open_model();
    apply(
        &mut m,
        Msg::Import(MsgImport::PictureEdited(
            "assets/a.png".into(),
            Ok("assets/a-edited-12345678.png".into()),
        )),
    );
    assert!(m.state.picture_edit.pending_edited_picture.is_none());
    assert!(
        m.state
            .notice
            .as_ref()
            .unwrap()
            .text
            .contains("assets/a-edited-12345678.png")
    );
}
