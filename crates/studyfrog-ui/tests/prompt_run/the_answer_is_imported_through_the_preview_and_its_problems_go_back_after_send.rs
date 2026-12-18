use super::*;

#[test]
pub(super) fn the_answer_is_imported_through_the_preview_and_its_problems_go_back_after_send() {
    let (_v, mut m, mut w) = opened("prompt-run-fix");
    connect(&mut m, "http://localhost:11434", false);
    run(&mut m, PromptRunMsg::Choose("flashcards"));
    run(&mut m, PromptRunMsg::Path(file("c", "cats and dogs")));
    let fx = run(&mut m, PromptRunMsg::Prepare);
    common::run_to_idle(&mut m, &mut w, fx);
    run(&mut m, PromptRunMsg::Send);
    let reply = "Sure!\n```csv\nstack,kind,title,front,back,tags\nanimals,card,,What is a cat?,A feline,\nanimals,card,,,empty front,\n```\n";
    run(&mut m, PromptRunMsg::Replied(Ok(reply.into())));
    assert_eq!(m.state.prompt_run.reply.as_deref(), Some(reply));

    let fx = run(&mut m, PromptRunMsg::ImportReply);
    common::run_to_idle(&mut m, &mut w, fx);
    let csv = m
        .state
        .transfer
        .preview
        .clone()
        .expect("the preview is open")
        .csv
        .expect("read as CSV");
    assert_eq!(csv.problems.len(), 1);

    let fx = run(&mut m, PromptRunMsg::AskToFix);
    assert!(
        fx.iter()
            .all(|e| !matches!(e, Effect::Assistant(EffectAssistant::AgentChat { .. }))),
        "shown first, not sent"
    );
    let out = m.state.prompt_run.outgoing.clone().unwrap();
    assert_eq!(out.len(), 3, "the request, the answer and the problems");
    assert_eq!(out[1].role, Role::Assistant);
    assert!(
        out[2].content.contains("row 3, column front"),
        "{}",
        out[2].content
    );
    assert_eq!(m.state.screen, Screen::Agent);
    let fx = run(&mut m, PromptRunMsg::Send);
    assert!(matches!(
        fx.as_slice(),
        [Effect::Assistant(EffectAssistant::AgentChat { .. })]
    ));
}

#[test]
pub(super) fn an_answer_without_csv_or_with_a_problem_is_not_imported() {
    let (_v, mut m, _w) = opened("prompt-run-none");
    run(
        &mut m,
        PromptRunMsg::Replied(Ok("PROBLEM: the file is empty".into())),
    );
    assert!(run(&mut m, PromptRunMsg::ImportReply).is_empty());
    assert!(
        m.state
            .prompt_run
            .error
            .as_deref()
            .unwrap()
            .contains("the file is empty")
    );
    run(&mut m, PromptRunMsg::Replied(Ok("just words".into())));
    assert!(run(&mut m, PromptRunMsg::ImportReply).is_empty());
    assert!(
        m.state
            .prompt_run
            .error
            .as_deref()
            .unwrap()
            .contains("no CSV block")
    );
}
