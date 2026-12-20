use super::*;
use crate::common::TempDir;
use studyfrog_ui::exec::Worker;
use studyfrog_ui::prompt_run::{MAX_TURNS, is_question, turns};

/// Runs the prompt on a file, sends it and gives the assistant's first answer: a question, not a CSV.
fn asked(label: &str) -> (TempDir, Model, Worker) {
    let (v, mut m, mut w) = opened(label);
    connect(&mut m, "http://localhost:11434", false);
    run(&mut m, PromptRunMsg::Choose("flashcards"));
    run(&mut m, PromptRunMsg::Path(file(label, "cats and dogs")));
    let fx = run(&mut m, PromptRunMsg::Prepare);
    common::run_to_idle(&mut m, &mut w, fx);
    run(&mut m, PromptRunMsg::Send);
    run(
        &mut m,
        PromptRunMsg::Replied(Ok("Which level is it for?".into())),
    );
    (v, m, w)
}

fn answer(m: &mut Model, text: &str) {
    run(m, PromptRunMsg::Draft(text.into()));
    run(m, PromptRunMsg::Answer);
}

#[test]
pub(super) fn a_question_is_not_a_failure_and_shows_the_answer_box() {
    let (_v, m, _w) = asked("questions-a");
    let reply = m.state.prompt_run.reply.clone().unwrap();
    assert!(is_question(&reply));
    assert!(m.state.prompt_run.error.is_none());
    assert!(!m.state.prompt_run.busy);
}

#[test]
pub(super) fn an_answer_is_shown_before_it_is_sent_and_the_file_is_not_read_again() {
    let (_v, mut m, _w) = asked("questions-b");
    answer(&mut m, "Year 7.");
    let out = m.state.prompt_run.outgoing.clone().expect("shown first");
    assert_eq!(out.len(), 3, "the request, the question and the answer");
    assert_eq!(out[2].content, "Year 7.");
    assert!(m.state.prompt_run.convo.len() == 2, "nothing went out yet");
    assert!(out[0].content.contains("mitochondrion") || out[0].content.contains("cats and dogs"));

    run(&mut m, PromptRunMsg::Cancel);
    assert!(m.state.prompt_run.outgoing.is_none());
    assert_eq!(m.state.prompt_run.draft, "Year 7.", "the answer is kept");

    let fx = run(&mut m, PromptRunMsg::Answer);
    assert!(fx.is_empty());
    let fx = run(&mut m, PromptRunMsg::Send);
    let [
        Effect::Assistant(EffectAssistant::AgentChat {
            messages, purpose, ..
        }),
    ] = fx.as_slice()
    else {
        panic!("{fx:?}")
    };
    assert_eq!((messages.len(), purpose), (3, &ChatPurpose::Prompt));
}

#[test]
pub(super) fn an_empty_answer_is_refused() {
    let (_v, mut m, _w) = asked("questions-c");
    run(&mut m, PromptRunMsg::Draft("   ".into()));
    run(&mut m, PromptRunMsg::Answer);
    assert_eq!(
        m.state.prompt_run.error.as_deref(),
        Some("Write an answer first.")
    );
    assert!(m.state.prompt_run.outgoing.is_none());
}

#[test]
pub(super) fn write_now_asks_for_the_file_and_the_turn_limit_stops_the_answers() {
    let (_v, mut m, _w) = asked("questions-d");
    run(&mut m, PromptRunMsg::WriteNow);
    let out = m.state.prompt_run.outgoing.clone().expect("shown first");
    assert!(
        out.last()
            .unwrap()
            .content
            .starts_with("Write the file now")
    );

    run(&mut m, PromptRunMsg::Cancel);
    for _ in 0..MAX_TURNS {
        answer(&mut m, "more");
        run(&mut m, PromptRunMsg::Send);
        run(&mut m, PromptRunMsg::Replied(Ok("And?".into())));
    }
    assert_eq!(turns(&m.state.prompt_run), MAX_TURNS);
    answer(&mut m, "one more");
    assert!(m.state.prompt_run.outgoing.is_none());
    assert!(
        m.state
            .prompt_run
            .error
            .as_deref()
            .unwrap()
            .contains("write the file now")
    );
}
