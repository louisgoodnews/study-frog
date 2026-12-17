use super::*;

#[test]
pub(super) fn the_executor_scores_against_a_real_card_offline() {
    let vault = sample_vault("score");
    let mut worker = worker_new(None);
    let open = execute(
        &mut worker,
        Effect::Vault(EffectVault::OpenVault(vault.path.display().to_string())),
        NOW_NS,
    );
    assert!(matches!(open[0], Msg::Vault(MsgVault::VaultOpened(Ok(_)))));
    let msgs = execute(
        &mut worker,
        Effect::Answer(studyfrog_ui::run_state::AnswerEffect::Score {
            run: Uid(500),
            item: Uid(10),
            answer: ("a".into(), None),
            words_only: false,
        }),
        NOW_NS,
    );
    let Msg::Rehearsal(MsgRehearsal::AnswerScored(uid, Ok(s))) = &msgs[0] else {
        panic!("{:?}", msgs[0])
    };
    assert_eq!(
        (*uid, s.score.verdict, s.rating),
        (Uid(10), Verdict::Correct, Rating::Good)
    );
    let none = execute(
        &mut worker,
        Effect::Answer(studyfrog_ui::run_state::AnswerEffect::Score {
            run: Uid(500),
            item: Uid(12),
            answer: ("a".into(), None),
            words_only: false,
        }),
        NOW_NS,
    );
    assert!(
        matches!(&none[0], Msg::Rehearsal(MsgRehearsal::AnswerScored(_, Err(e))) if e.contains("cards and questions"))
    );
}
