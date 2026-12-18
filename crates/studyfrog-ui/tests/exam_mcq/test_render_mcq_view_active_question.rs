use super::*;

#[test]
pub(super) fn test_render_mcq_view_active_question() {
    let mut state = new_mcq_state();
    let q = sample_question(
        "Which planet is closest to the Sun?",
        "Mercury",
        &["Venus", "Earth", "Mars"],
    );
    mcq_load_question(&mut state, q);
    mcq_select_choice(&mut state, 0);

    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(Default::default(), |ui| {
        render_mcq_view(ui, &mut state);
    });
    output.textures_delta.clear();
}

#[test]
pub(super) fn test_render_mcq_view_revealed_and_report() {
    let mut state = new_mcq_state();
    let q = sample_question("What is 5*5?", "25", &["20", "30", "15"]);
    mcq_load_question(&mut state, q);
    mcq_select_choice(&mut state, 1); // incorrect choice
    mcq_submit_or_next(&mut state);
    assert!(state.is_revealed);

    // Render revealed feedback state
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(Default::default(), |ui| {
        render_mcq_view(ui, &mut state);
    });
    output.textures_delta.clear();

    // Advance to report state
    mcq_submit_or_next(&mut state);
    assert!(state.current_question.is_none());
    assert_eq!(state.total_answered, 1);

    // Render report state
    let mut output2 = ctx.run_ui(Default::default(), |ui| {
        render_mcq_view(ui, &mut state);
    });
    output2.textures_delta.clear();
}
