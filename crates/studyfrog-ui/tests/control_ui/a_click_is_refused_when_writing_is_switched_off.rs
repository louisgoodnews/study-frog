use super::*;

#[test]
pub(super) fn a_click_is_refused_when_writing_is_switched_off() {
    let (vault, logs) = (sample_vault("ctl-ui-ro"), temp_dir("ctl-ui-ro-logs"));
    let read_only = ControlPolicy {
        allow_write: false,
        allow_destructive: false,
    };
    let mut e = engine(&vault.path, &logs.path, read_only);
    let r = ask(&mut e, "ui click Save");
    assert_eq!(r["ok"], false, "{r}");
    assert!(
        r["error"]
            .as_str()
            .unwrap()
            .contains("writing is switched off"),
        "{r}"
    );
}
