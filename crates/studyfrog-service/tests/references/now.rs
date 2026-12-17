use super::*;

pub(super) const NOW: i64 = 1_800_000_000_000;

pub(super) const STACK_A: &str = "00000000000000000000000001";

pub(super) const STACK_B: &str = "00000000000000000000000002";

pub(super) struct Dir(pub(super) PathBuf);

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

pub(super) fn vault(label: &str, referenced: bool) -> Dir {
    let dir = std::env::temp_dir().join(format!("studyfrog-refs-{label}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("a")).unwrap();
    fs::create_dir_all(dir.join("b")).unwrap();
    let w = |p: &str, t: String| fs::write(dir.join(p), t).unwrap();
    w(
        "a/_stack.md",
        format!("---\nid: {STACK_A}\nkind: stack\ntitle: Alpha\n---\n"),
    );
    w(
        "b/_stack.md",
        format!("---\nid: {STACK_B}\nkind: stack\ntitle: Beta\n---\n"),
    );
    let by = if referenced {
        format!("referenced_by: [{STACK_B}]\n")
    } else {
        String::new()
    };
    w(
        "a/shared.md",
        format!(
            "---\nid: 0000000000000000000000000A\nkind: card\ntitle: Shared\n{by}---\nq\n???\na\n"
        ),
    );
    w(
        "a/own.md",
        "---\nid: 0000000000000000000000000B\nkind: card\ntitle: Own A\n---\nq2\n???\na2\n"
            .to_owned(),
    );
    w(
        "b/own.md",
        "---\nid: 0000000000000000000000000C\nkind: question\ntitle: Own B\n---\nq3\n???\na3\n"
            .to_owned(),
    );
    Dir(dir)
}

pub(super) fn run_of(
    session: &studyfrog_service::session::VaultSession,
    stacks: &[u128],
) -> Vec<Uid> {
    let mut plan: RunPlan = plan_sequential();
    plan.filter.stacks = stacks.iter().map(|s| Uid(*s)).collect();
    let day = studyfrog_service::day::day_from(UnixMs(NOW - NOW.rem_euclid(86_400_000)));
    let req = NewRun {
        plan,
        mode: RunMode::Flip,
        uid: Uid(99),
        now: UnixMs(NOW),
        day,
        global_budget: studyfrog_rehearsal::queue::candidate::budget_unlimited(),
    };
    new_run(
        &session.conn,
        req,
        &studyfrog_core::settings::vault_settings_default(),
    )
    .unwrap()
    .queue
}

#[test]
pub(super) fn a_referenced_item_counts_in_the_summary_of_every_stack_that_holds_it() {
    let v = vault("summary", true);
    let (s, _) = open_vault(v.0.to_str().unwrap()).unwrap();
    let a = stack_summary(&s.conn, "a", UnixMs(NOW)).unwrap();
    let b = stack_summary(&s.conn, "b", UnixMs(NOW)).unwrap();
    assert_eq!(a.types, [0, 2, 0], "Alpha: its two cards");
    assert_eq!(
        b.types,
        [0, 1, 1],
        "Beta: its question and the card it references"
    );
}

#[test]
pub(super) fn a_run_over_a_stack_includes_what_it_references_and_a_run_over_both_queues_it_once() {
    let v = vault("run", true);
    let (s, _) = open_vault(v.0.to_str().unwrap()).unwrap();
    let only_b = run_of(&s, &[2]);
    assert!(
        only_b.contains(&Uid(0xA)) && only_b.contains(&Uid(0xC)) && !only_b.contains(&Uid(0xB))
    );
    let only_a = run_of(&s, &[1]);
    assert!(
        only_a.contains(&Uid(0xA)) && only_a.contains(&Uid(0xB)) && !only_a.contains(&Uid(0xC))
    );
    let both = run_of(&s, &[1, 2]);
    assert_eq!(
        both.iter().filter(|u| **u == Uid(0xA)).count(),
        1,
        "queued once"
    );
    assert_eq!(both.len(), 3);
}

#[test]
pub(super) fn reports_and_the_library_show_the_second_stack() {
    let v = vault("rows", true);
    let (s, _) = open_vault(v.0.to_str().unwrap()).unwrap();
    let rows = load_library_rows(&s, UnixMs(NOW)).unwrap();
    let shared = rows.iter().find(|r| r.uid == Uid(0xA)).unwrap();
    assert_eq!(shared.row.also_in, ["Beta"]);
    assert_eq!(
        shared.row.stacks.last().map(String::as_str),
        Some("Alpha"),
        "its primary stack stays"
    );
    let own = rows.iter().find(|r| r.uid == Uid(0xB)).unwrap();
    assert!(own.row.also_in.is_empty());
    let report = explore(&s, (Scope::Stack("b".into()), Period::All), UnixMs(NOW), 0).unwrap();
    let titles: Vec<&str> = report.rows.iter().map(|r| r.label.as_str()).collect();
    assert!(
        titles.contains(&"Own B") && titles.contains(&"Shared"),
        "{titles:?}"
    );
}
