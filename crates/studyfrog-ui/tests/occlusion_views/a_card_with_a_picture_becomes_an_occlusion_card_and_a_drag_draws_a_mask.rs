use super::*;

#[test]
pub(super) fn a_card_with_a_picture_becomes_an_occlusion_card_and_a_drag_draws_a_mask() {
    let root = root();
    let mut h = egui_kittest::Harness::builder()
        .allow_missing_glyphs()
        .with_size(eframe::egui::vec2(1000.0, 1600.0))
        .build_ui_state(
            |ui, (model, effects): &mut common::views::App| {
                effects.extend(studyfrog_ui::model::frame(model, ui))
            },
            (card_page(&root), Vec::new()),
        );
    settle(&mut h);
    h.get_by_label("Make this an image occlusion card").click();
    settle(&mut h);
    let o = h
        .state()
        .0
        .state
        .editor
        .as_ref()
        .unwrap()
        .form
        .occlusion
        .clone()
        .unwrap();
    assert_eq!((o.image.as_str(), o.masks.len()), ("assets/brain.png", 0));
    let pic = h
        .get_by_label("Picture with 0 masks: drag to draw a mask")
        .rect();
    assert!(pic.max.y < 1600.0, "{pic:?}");
    let (from, to) = (pic.min + (pic.size() * 0.2), pic.min + (pic.size() * 0.5));
    h.hover_at(from);
    h.run();
    h.drag_at(from);
    h.run();
    for step in 1..=6 {
        h.hover_at(from + (to - from) * (step as f32 / 6.0));
        h.run();
    }
    h.drop_at(to);
    h.run_steps(3);
    let o = h
        .state()
        .0
        .state
        .editor
        .as_ref()
        .unwrap()
        .form
        .occlusion
        .clone()
        .unwrap();
    assert_eq!(o.masks.len(), 1, "one mask drawn");
    let m = &o.masks[0];
    let near = |v: u16, want: u16| v.abs_diff(want) <= 300;
    assert!(
        near(m.x, 2000) && near(m.y, 2000) && near(m.w, 3000) && near(m.h, 3000),
        "{m:?}"
    );
    h.get_by_label("Label of mask 1").focus();
    h.get_by_label("Label of mask 1").type_text("Hippocampus");
    h.run_steps(2);
    let o = h
        .state()
        .0
        .state
        .editor
        .as_ref()
        .unwrap()
        .form
        .occlusion
        .clone()
        .unwrap();
    assert_eq!(o.masks[0].label, "Hippocampus");
    h.get_by_label("Hide one, guess one").click();
    h.run_steps(2);
    let e = h.state().0.state.editor.as_ref().unwrap();
    assert_eq!(
        e.form.occlusion.as_ref().unwrap().mode,
        OcclusionMode::HideOne
    );
    let doc = studyfrog_ui::edit_form::apply_form(&e.doc, &e.form).unwrap();
    let text = studyfrog_md::render::render_doc(&doc).unwrap();
    assert!(
        text.contains("mode: hide_one") && text.contains("Hippocampus\""),
        "{text}"
    );
    h.get_by_label("Delete mask 1").click();
    h.run_steps(2);
    let o = h
        .state()
        .0
        .state
        .editor
        .as_ref()
        .unwrap()
        .form
        .occlusion
        .clone()
        .unwrap();
    assert!(o.masks.is_empty(), "deleted");
}
