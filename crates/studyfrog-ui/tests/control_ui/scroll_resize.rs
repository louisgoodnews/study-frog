use super::*;

#[test]
pub(super) fn scroll_words_parse_direction_label_and_points() {
    assert_eq!(
        cmd("ui scroll \"Question 0\" down 20000"),
        Command::Ui(UiCmd::Scroll {
            label: "Question 0".into(),
            points: 20000,
        })
    );
    assert_eq!(
        cmd("ui scroll Question 0 down 20000"),
        Command::Ui(UiCmd::Scroll {
            label: "Question 0".into(),
            points: 20000,
        })
    );
    assert_eq!(
        cmd("ui scroll Save up 50"),
        Command::Ui(UiCmd::Scroll {
            label: "Save".into(),
            points: -50,
        })
    );
    assert_eq!(
        cmd("ui scroll Save down"),
        Command::Ui(UiCmd::Scroll {
            label: "Save".into(),
            points: 200,
        })
    );
}

#[test]
pub(super) fn scroll_words_refuse_a_missing_part() {
    assert!(parse_request("ui scroll").is_err());
    assert!(parse_request("ui scroll Save").is_err());
    assert!(parse_request("ui scroll Save sideways 10").is_err());
    assert!(parse_request("ui scroll down 10").is_err());
}

#[test]
pub(super) fn resize_words_parse_width_by_height() {
    assert_eq!(
        cmd("ui resize 1600x900"),
        Command::Ui(UiCmd::Resize(1600, 900))
    );
    assert_eq!(
        cmd("ui resize 800X900"),
        Command::Ui(UiCmd::Resize(800, 900))
    );
}

#[test]
pub(super) fn resize_words_refuse_a_bad_size() {
    assert!(parse_request("ui resize").is_err());
    assert!(parse_request("ui resize 900").is_err());
    assert!(parse_request("ui resize 0x900").is_err());
    assert!(parse_request("ui resize bigxsmall").is_err());
}

#[test]
pub(super) fn scroll_and_resize_are_writes() {
    assert_eq!(class_of(&cmd("ui scroll Save down 10")), Class::Write);
    assert_eq!(class_of(&cmd("ui resize 800x900")), Class::Write);
}

#[test]
pub(super) fn scroll_and_resize_are_refused_headless_with_the_reason() {
    let (vault, logs) = (
        sample_vault("ctl-ui-scroll"),
        temp_dir("ctl-ui-scroll-logs"),
    );
    let mut e = engine(&vault.path, &logs.path, policy_default());
    for line in ["ui scroll Save down 100", "ui resize 800x900"] {
        let r = ask(&mut e, line);
        assert_eq!(r["ok"], false, "{line}: {r}");
        assert!(
            r["error"]
                .as_str()
                .unwrap()
                .contains("the widget tree is in a window"),
            "{line}: {r}"
        );
    }
}
