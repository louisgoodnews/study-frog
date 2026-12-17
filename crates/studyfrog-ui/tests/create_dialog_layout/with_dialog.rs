use super::*;

pub(super) fn with_dialog() -> Model {
    let mut m = open_model();
    apply(&mut m, Msg::Modal(ModalMsg::OpenCreate));
    m
}

#[test]
pub(super) fn the_dialog_starts_with_the_defaults_and_sends_what_was_chosen() {
    let mut m = with_dialog();
    let Some(Modal::Create(f)) = &m.state.modal else {
        panic!()
    };
    assert_eq!(
        (f.priority, f.difficulty),
        (Priority::Medium, Difficulty::Difficult)
    );
    apply(
        &mut m,
        Msg::Modal(ModalMsg::Edit(studyfrog_ui::modal::Field::Text, "q".into())),
    );
    apply(
        &mut m,
        Msg::Modal(ModalMsg::Edit(
            studyfrog_ui::modal::Field::Answer,
            "a".into(),
        )),
    );
    apply(&mut m, Msg::Modal(ModalMsg::SetPriority(Priority::Highest)));
    apply(
        &mut m,
        Msg::Modal(ModalMsg::SetDifficulty(Difficulty::Easy)),
    );
    let fx = apply(&mut m, Msg::Modal(ModalMsg::Submit));
    let [Effect::Import(EffectImport::CreateItem { choices, .. })] = &fx[..] else {
        panic!("{fx:?}")
    };
    assert_eq!(*choices, (Some(Priority::Highest), Some(Difficulty::Easy)));
}

#[test]
pub(super) fn the_stack_and_the_type_are_in_the_header_and_the_editors_and_the_dialog_can_be_resized()
 {
    let mut h = harness(with_dialog());
    h.run_steps(8);
    assert_all_named(&h, "create dialog layout");
    for name in [
        "Parent stack",
        "Type of item",
        "Title",
        "Resize Front",
        "Resize Back",
        "Resize the dialog",
        "Enlarge the dialog",
        "More",
        "More fields",
    ] {
        assert!(h.query_all_by_label(name).count() >= 1, "missing {name}");
    }
    h.get_by_label("More fields").click();
    h.run_steps(4);
    for name in ["Priority", "Difficulty"] {
        assert!(h.query_all_by_label(name).count() >= 1, "missing {name}");
    }
    h.get_by_label("Enlarge the dialog").click();
    h.run_steps(8);
    assert!(h.query_by_label("Shrink the dialog").is_some());
    h.get_by_label("Shrink the dialog").click();
    h.run_steps(8);
    assert!(h.query_by_label("Enlarge the dialog").is_some());
}

pub(super) fn rect_of(
    h: &egui_kittest::Harness<'_, common::views::App>,
    label: &str,
) -> eframe::egui::Rect {
    use egui_kittest::kittest::NodeT;
    let b = h
        .get_by_label(label)
        .accesskit_node()
        .bounding_box()
        .unwrap();
    eframe::egui::Rect::from_min_max(
        eframe::egui::pos2(b.x0 as f32, b.y0 as f32),
        eframe::egui::pos2(b.x1 as f32, b.y1 as f32),
    )
}

#[test]
pub(super) fn at_the_normal_width_no_header_control_overlaps_another() {
    let mut m = with_dialog();
    m.state.vault.as_mut().unwrap().overview.stacks[0].title =
        "Psychologische Diagnostik und Evaluation".into();
    let mut h = harness(m);
    h.run_steps(8);
    let names = [
        "Parent stack",
        "Type of item",
        "Enlarge the dialog",
        "More",
        "Close",
    ];
    let rects: Vec<_> = names.iter().map(|n| (*n, rect_of(&h, n))).collect();
    for (i, (a, ra)) in rects.iter().enumerate() {
        for (b, rb) in &rects[i + 1..] {
            assert!(!ra.intersects(*rb), "{a} {ra:?} overlaps {b} {rb:?}");
        }
    }
    assert!(
        rect_of(&h, "Type of item").width() >= 90.0,
        "the type name is not cut"
    );
}
