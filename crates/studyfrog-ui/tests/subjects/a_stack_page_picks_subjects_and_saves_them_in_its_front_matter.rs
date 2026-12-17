use super::*;

#[test]
pub(super) fn a_stack_page_picks_subjects_and_saves_them_in_its_front_matter() {
    let mut m = model();
    open_doc(
        &mut m,
        "french/_stack.md",
        "---\nid: 0000000000000000000000000A\nkind: stack\ntitle: French\n---\n",
    );
    let mut h = harness(m);
    h.run_steps(2);
    h.get_by_label("Subject: Maths").click();
    h.run_steps(2);
    let e = h.state().0.state.editor.as_ref().unwrap();
    assert_eq!(e.form.subjects, ["Maths"]);
    let saved = studyfrog_ui::edit_form::apply_form(&e.doc, &e.form).unwrap();
    assert_eq!(
        studyfrog_md::extra::extra_value(&saved, "subjects").as_deref(),
        Some("Maths")
    );
    h.get_by_label("Subject: Maths").click();
    h.run_steps(2);
    let e = h.state().0.state.editor.as_ref().unwrap();
    let saved = studyfrog_ui::edit_form::apply_form(&e.doc, &e.form).unwrap();
    assert_eq!(studyfrog_md::extra::extra_value(&saved, "subjects"), None);
    assert_all_named(&h, "stack page with subjects");
}

#[test]
pub(super) fn an_item_page_shows_the_subjects_and_teacher_of_its_stack() {
    let mut m = model();
    m.state.vault.as_mut().unwrap().overview.stacks[0].subjects = vec!["Maths".into()];
    let folder = m.state.vault.as_ref().unwrap().overview.stacks[0]
        .folder
        .clone();
    open_doc(
        &mut m,
        &format!("{folder}/c.md"),
        "---\nid: 0000000000000000000000000A\nkind: card\ntitle: C\n---\nq\n???\na\n",
    );
    let mut h = harness(m);
    h.run_steps(2);
    assert!(h.query_by_label("Subjects (from the stack)").is_some());
    assert!(h.query_by_label("Maths, taught by Rivera").is_some());
}
