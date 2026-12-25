//! Keyboard mark placement test for the picture annotation canvas.

use super::common;
use super::harness;
use eframe::egui::{Key, accesskit::Role};
use egui_kittest::kittest::Queryable;
use studyfrog_service::image_marks::Mark;
use studyfrog_ui::image_marks_ui::MarkTool;
use studyfrog_ui::model::apply;
use studyfrog_ui::msg::{Msg, MsgImport};

#[test]
fn keyboard_places_marks_when_annotation_canvas_is_focused() {
    let dir = common::temp_dir("image-annotate-kb");
    std::fs::create_dir_all(dir.path.join("assets")).unwrap();
    image::RgbaImage::from_pixel(80, 60, image::Rgba([20, 120, 220, 255]))
        .save(dir.path.join("assets/a.png"))
        .unwrap();
    let mut m = harness::note_with_picture(&dir.path.display().to_string(), "assets/a.png");
    apply(
        &mut m,
        Msg::Import(MsgImport::AnnotateStart("assets/a.png".into())),
    );
    let mut h = common::views::harness(m);
    for _ in 0..4 {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    h.get_by_role(Role::Canvas).focus();
    h.key_press(Key::Enter);
    h.run_steps(1);
    let marks = &h
        .state()
        .0
        .state
        .picture_edit
        .annotate
        .as_ref()
        .unwrap()
        .marks;
    assert_eq!(marks.len(), 1);
    assert!(matches!(marks[0], Mark::Box { .. }));

    apply(
        &mut h.state_mut().0,
        Msg::Import(MsgImport::AnnotateTool(MarkTool::Text)),
    );
    apply(
        &mut h.state_mut().0,
        Msg::Import(MsgImport::AnnotateLabel("Note".into())),
    );
    h.run_steps(1);
    h.get_by_role(Role::Canvas).focus();
    h.key_press(Key::Space);
    h.run_steps(1);
    let marks = &h
        .state()
        .0
        .state
        .picture_edit
        .annotate
        .as_ref()
        .unwrap()
        .marks;
    assert_eq!(marks.len(), 2);
    assert!(matches!(&marks[1], Mark::Text { text, .. } if text == "Note"));

    apply(
        &mut h.state_mut().0,
        Msg::Import(MsgImport::AnnotateTool(MarkTool::Arrow)),
    );
    h.run_steps(1);
    h.get_by_role(Role::Canvas).focus();
    h.key_press(Key::Enter);
    h.run_steps(1);
    let annotate = h
        .state()
        .0
        .state
        .picture_edit
        .annotate
        .as_ref()
        .expect("Enter on focused canvas must not confirm/close annotation modal");
    assert_eq!(annotate.marks.len(), 3);
    assert!(matches!(annotate.marks[2], Mark::Arrow { .. }));
}
