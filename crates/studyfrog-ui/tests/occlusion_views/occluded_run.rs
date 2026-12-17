use super::*;

pub(super) fn occluded_run(root: &str, mode: RunMode) -> Model {
    let mut m = with_vault(running_model(mode), root);
    let masks = vec![
        Mask {
            x: 1000,
            y: 1000,
            w: 2000,
            h: 1000,
            label: "Hippocampus".into(),
        },
        Mask {
            x: 5000,
            y: 5000,
            w: 2000,
            h: 1000,
            label: "Thalamus".into(),
        },
    ];
    let content = ItemContent {
        title: "Brain".into(),
        prompt: "Name the part.".into(),
        answer: "**Hippocampus**".into(),
        expected: Some("Hippocampus".into()),
        occlusion: Some(Box::new(OcclusionView {
            image: "assets/brain.png".into(),
            mode: OcclusionMode::HideAll,
            masks,
            active: 0,
        })),
        ..Default::default()
    };
    apply(
        &mut m,
        Msg::Rehearsal(MsgRehearsal::ItemLoaded(Uid(1), Ok(content))),
    );
    m
}

#[test]
pub(super) fn a_run_hides_and_marks_the_asked_mask_and_uncovers_it_on_the_flip() {
    let root = root();
    let mut h = harness(occluded_run(&root, RunMode::Flip));
    settle(&mut h);
    assert!(
        h.query_by_label("Picture with 2 masks, mask 1 hidden and marked")
            .is_some()
    );
    assert!(h.query_by_label("Hippocampus").is_none());
    let mut m = std::mem::take(&mut h.state_mut().0);
    act(&mut m, 1.0, Action::Flip);
    let mut h = harness(m);
    settle(&mut h);
    assert!(
        h.query_by_label("Picture with 2 masks, mask 1 uncovered")
            .is_some()
    );
    assert!(
        h.query_by_label("Hippocampus").is_some(),
        "the label is the answer"
    );
}

#[test]
pub(super) fn a_typed_answer_is_compared_with_the_label() {
    let root = root();
    let mut m = occluded_run(&root, RunMode::Answer);
    let fx = act(&mut m, 1.0, Action::SubmitAnswer("hippocampus".into()));
    assert!(fx.iter().any(|e| matches!(e,
        studyfrog_ui::effect::Effect::Answer(studyfrog_ui::run_state::AnswerEffect::Score { answer, .. })
            if answer.1.as_deref() == Some("Hippocampus"))));
}
