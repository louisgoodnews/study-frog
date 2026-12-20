use super::*;

pub(super) fn cmd(line: &str) -> Command {
    parse_request(line).unwrap().cmd
}

pub(super) fn screen(line: &str) -> ScreenCmd {
    match cmd(line) {
        Command::Screens(c) => c,
        other => panic!("{line} is not a screen command: {other:?}"),
    }
}

#[test]
pub(super) fn the_screen_words_parse_to_their_commands() {
    assert_eq!(
        screen("achievements"),
        ScreenCmd::Achievements(AchievementsCmd::List)
    );
    assert_eq!(
        screen("achievements filter stack french"),
        ScreenCmd::Achievements(AchievementsCmd::Filter(AchFilter::Stack("french".into())))
    );
    assert_eq!(screen("graph"), ScreenCmd::Graph);
    assert_eq!(
        screen("assistant"),
        ScreenCmd::Assistant(AssistantCmd::State)
    );
    assert_eq!(
        screen("assistant send \"Explain recall\""),
        ScreenCmd::Assistant(AssistantCmd::Send("Explain recall".into()))
    );
    assert_eq!(screen("settings"), ScreenCmd::Settings(SettingsCmd::Read));
    assert_eq!(
        screen("settings slow-answer off"),
        ScreenCmd::Settings(SettingsCmd::SlowAnswer(false))
    );
    assert_eq!(screen("match"), ScreenCmd::Match(MatchCmd::State));
    assert_eq!(screen("match start"), ScreenCmd::Match(MatchCmd::Start));
    assert_eq!(screen("folders"), ScreenCmd::Folders(FoldersCmd::List));
    assert_eq!(
        screen("folders open french"),
        ScreenCmd::Folders(FoldersCmd::Open("french".into()))
    );
    assert_eq!(
        screen("pdf open lecture.pdf"),
        ScreenCmd::PdfOpen("lecture.pdf".into())
    );
    assert_eq!(
        cmd("stack delete french"),
        Command::Stack(StackCmd::Delete("french".into()))
    );
}

#[test]
pub(super) fn the_screen_words_refuse_what_they_do_not_name() {
    for bad in [
        "achievements sort",
        "graph now",
        "assistant send",
        "settings tab study",
        "match stop",
        "folders move x",
        "pdf move x",
        "stack delete",
    ] {
        assert!(parse_request(bad).is_err(), "{bad} should not parse");
    }
}

#[test]
pub(super) fn reads_are_read_and_the_changes_are_write_except_stack_delete() {
    for line in [
        "achievements",
        "achievements filter global",
        "graph",
        "assistant",
        "settings",
        "match",
        "folders",
        "folders open french",
        "pdf open a.pdf",
    ] {
        assert_eq!(class_of(&cmd(line)), Class::Read, "{line}");
    }
    for line in [
        "assistant send hi",
        "settings slow-answer on",
        "match start",
    ] {
        assert_eq!(class_of(&cmd(line)), Class::Write, "{line}");
    }
    assert_eq!(class_of(&cmd("stack delete french")), Class::Destructive);
}

#[test]
pub(super) fn every_new_command_has_a_help_row() {
    let r = ask(
        &mut engine(
            &sample_vault("ctl-help-screens").path,
            &temp_dir("ctl-help-screens-logs").path,
            policy_default(),
        ),
        "help",
    );
    let text = r["result"]["commands"].to_string();
    for usage in [
        "ui find",
        "ui click",
        "ui scroll",
        "ui resize",
        "achievements filter",
        "graph",
        "assistant send",
        "settings slow-answer",
        "match start",
        "folders open",
        "pdf open",
        "stack delete",
    ] {
        assert!(text.contains(usage), "no help row for {usage}");
    }
}
