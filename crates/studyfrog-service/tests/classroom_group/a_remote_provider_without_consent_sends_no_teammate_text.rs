use super::*;

#[test]
pub(super) fn a_remote_provider_without_consent_sends_no_teammate_text() {
    let (_d, s) = vault("group-consent");
    let id = start(&s);
    let task = with_group_task(&s, id);
    let p = remote(false);
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let log = RefCell::new(Vec::new());
    assert!(group_contributions(&lecture, &mut numbered(&log), AT, task, 0).is_err());
    assert!(log.borrow().is_empty());
}

#[test]
pub(super) fn a_failing_teammate_stores_no_contribution() {
    let (_d, s) = vault("group-failure");
    let id = start(&s);
    let task = with_group_task(&s, id);
    let p = local();
    let lecture = Lecture {
        vault: &s,
        provider: &p,
        id,
    };
    let mut down = |_: &[PromptMessage]| -> Result<String, String> { Err("down".to_owned()) };
    let err = group_contributions(&lecture, &mut down, AT, task, 0).unwrap_err();
    assert!(matches!(err, ServiceError::Io(_)), "{err:?}");
    assert!(stored(&s, id).turns.is_empty());
}
