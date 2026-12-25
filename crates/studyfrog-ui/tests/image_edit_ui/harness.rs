use super::common;
use super::common::views::{App, harness, info};
use eframe::egui::Key;
use egui_kittest::kittest::Queryable;
use studyfrog_core::uid::Uid;
use studyfrog_md::blocks::Link;
use studyfrog_service::document::LoadedDoc;
use studyfrog_service::image_edit::{EditOp, Turn};
use studyfrog_service::image_marks::{Mark, Point};
use studyfrog_ui::effect::{Effect, EffectImport};
use studyfrog_ui::image_marks_ui::MarkTool;
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::{Msg, MsgEditor, MsgImport};

pub fn open_model() -> Model {
    super::common::views::open_model()
}

pub fn note_with_picture(root: &str, rel: &str) -> Model {
    let mut m = open_model();
    let mut v = info();
    v.root = root.into();
    m.state.vault = Some(v);
    let doc = studyfrog_md::parse::parse_doc(&format!(
        "---\nid: 0000000000000000000000000A\nkind: note\ntitle: N\n---\n![pic]({rel})\n"
    ))
    .unwrap();
    let loaded = LoadedDoc {
        path: "s/n.md".into(),
        doc,
        hash: 1,
    };
    apply(
        &mut m,
        Msg::Editor(MsgEditor::DocumentLoaded(Uid(0xA), Ok(loaded))),
    );
    m
}

#[test]
fn keyboard_picture_actions_crop_resize_annotate_and_use_copy_work_in_harness() {
    let dir = common::temp_dir("image-edit-ui");
    std::fs::create_dir_all(dir.path.join("assets")).unwrap();
    image::RgbaImage::from_pixel(80, 60, image::Rgba([20, 120, 220, 255]))
        .save(dir.path.join("assets/a.png"))
        .unwrap();
    let mut h = harness(note_with_picture(
        &dir.path.display().to_string(),
        "assets/a.png",
    ));
    h.get_by_label("Body: preview below").click();
    for _ in 0..8 {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(15));
    }
    h.get_by_label("Edit picture…").click();
    h.run_steps(2);
    h.get_by_label("Save a copy turned right").click();
    h.run_steps(1);
    assert!(h.state().1.iter().any(|e| matches!(
        e,
        Effect::Import(EffectImport::EditPicture(p, EditOp::Rotate(Turn::Right)))
            if p == "assets/a.png"
    )));
    h.get_by_label("Edit picture…").click();
    h.run_steps(2);
    h.get_by_label("Crop the picture").click();
    h.run_steps(1);
    h.key_press(Key::ArrowRight);
    h.run_steps(1);
    h.key_press(Key::Enter);
    h.run_steps(1);
    assert!(h.state().1.iter().any(|e| matches!(
        e,
        Effect::Import(EffectImport::EditPicture(p, EditOp::Crop(_))) if p == "assets/a.png"
    )));
    let (model, effects): &mut App = h.state_mut();
    effects.clear();
    apply(
        model,
        Msg::Import(MsgImport::ResizeStart(
            "assets/a.png".into(),
            Some([80, 60]),
        )),
    );
    h.run_steps(1);
    h.key_press(Key::Enter);
    h.run_steps(1);
    assert!(h.state().1.iter().any(|e| matches!(
        e,
        Effect::Import(EffectImport::EditPicture(
            _,
            EditOp::Resize {
                width: 80,
                height: 60,
                ..
            }
        ))
    )));
    let (model, effects): &mut App = h.state_mut();
    effects.clear();
    apply(
        model,
        Msg::Import(MsgImport::AnnotateStart("assets/a.png".into())),
    );
    apply(
        model,
        Msg::Import(MsgImport::AnnotateAdd(Mark::Box {
            from: Point { x: 0.1, y: 0.1 },
            to: Point { x: 0.5, y: 0.5 },
        })),
    );
    h.run_steps(1);
    h.key_press(Key::Num2);
    h.run_steps(1);
    assert_eq!(
        h.state()
            .0
            .state
            .picture_edit
            .annotate
            .as_ref()
            .unwrap()
            .tool,
        MarkTool::Arrow
    );
    h.key_press(Key::Enter);
    h.run_steps(1);
    assert!(h.state().1.iter().any(|e| matches!(
        e,
        Effect::Import(EffectImport::AnnotatePicture(p, m))
            if p == "assets/a.png" && m.len() == 1
    )));
    apply(
        &mut h.state_mut().0,
        Msg::Import(MsgImport::PictureEdited(
            "assets/a.png".into(),
            Ok("assets/a-edited-aaaaaaaa.png".into()),
        )),
    );
    h.run_steps(1);
    h.get_by_label("Use this copy in the open item").click();
    h.run_steps(1);
    let preview = &h.state().0.state.editor.as_ref().unwrap().previews[0];
    assert!(format!("{preview:?}").contains(&format!(
        "{:?}",
        Link::Image("assets/a-edited-aaaaaaaa.png".into())
    )));
}
