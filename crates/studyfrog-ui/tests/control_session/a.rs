use super::*;

pub(super) const A: &str = control_common::CARD_A;

#[test]
pub(super) fn a_session_navigates_queries_creates_and_edits_through_one_stream() {
    let (vault, logs) = (sample_vault("ctl-session"), temp_dir("ctl-session-logs"));
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let input = format!(
        "state\n\n{}\nnav library\nquery type = card order by title\n\
         item create card \"Le chat\" --text cat --answer \"le chat\" --stack french\n\
         item edit {A} back la réponse\nitem color {A} \"#336699\"\nstack create Bio\n\
         item move {A} bio\nback\nbogus\n",
        json!({"id": "n1", "cmd": "nav", "args": ["calendar"]})
    );
    let r = session(&mut e, &logs.path, &input);
    assert_eq!(r.len(), 11, "one answer per non-blank line: {r:#?}");
    assert_eq!(r[0]["result"]["vault"]["stacks"][0]["title"], "French");
    assert_eq!(
        (&r[1]["id"], &r[1]["result"]["screen"]),
        (&json!("n1"), &json!("calendar"))
    );
    assert_eq!(r[2]["result"]["library"]["total"], 4);
    let rows = r[3]["result"]["rows"].as_array().unwrap();
    let titles: Vec<&str> = rows.iter().map(|x| x["title"].as_str().unwrap()).collect();
    assert_eq!(titles, ["A", "B"]);
    assert_eq!(r[4]["result"]["notice"]["text"], "Created \"Le chat\".");
    let card = std::fs::read_to_string(vault.path.join("bio/a.md")).unwrap();
    assert!(
        card.contains("la réponse") && card.contains("#336699"),
        "{card}"
    );
    assert_eq!(r[7]["ok"], true, "{}", r[7]);
    assert_eq!(r[8]["ok"], true, "{}", r[8]);
    assert!(
        vault.path.join("bio/a.md").exists(),
        "the card moved into the new stack"
    );
    assert_eq!(r[9]["ok"], true);
    assert!(
        r[10]["error"]
            .as_str()
            .unwrap()
            .contains("unknown command bogus")
    );
    let created = std::fs::read_dir(vault.path.join("french"))
        .unwrap()
        .count();
    assert_eq!(created, 4, "_stack.md, b.md, c.md and the new card");
}

#[test]
pub(super) fn a_rehearsal_is_stepped_through_and_its_reviews_are_saved() {
    let (vault, logs) = (sample_vault("ctl-run"), temp_dir("ctl-run-logs"));
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let input = "rehearse setup --preset spaced --stack french\nrehearse start\nrehearse mark easy\n\
                 rehearse flip\nrehearse rate good\nrehearse skip\nrehearse pause\nrehearse resume\n\
                 rehearse stop\nrehearse leave\n";
    let r = session(&mut e, &logs.path, input);
    assert!(r.iter().all(|x| x["ok"] == true), "{r:#?}");
    assert_eq!(
        r[0]["result"]["rehearse"]["preview"],
        json!({"status": "count", "items": 3})
    );
    let run = |i: usize| r[i]["result"]["rehearse"]["run"].clone();
    assert_eq!(
        (run(1)["state"].clone(), run(1)["phase"].clone()),
        (json!("running"), json!("shown"))
    );
    assert_eq!(
        run(1)["answer"],
        Value::Null,
        "the answer is hidden until flipped"
    );
    assert_eq!(run(3)["phase"], "revealed");
    assert!(run(3)["answer"].is_string());
    assert_eq!(run(4)["position"], 1);
    assert_eq!(run(6)["paused"], true);
    assert_eq!(run(7)["paused"], false);
    assert_eq!(run(8)["state"], "aborted");
    assert_eq!(run(9), Value::Null);
    let conn = &e.worker.session.as_ref().unwrap().conn;
    let reviews: i64 = conn
        .query_row("SELECT COUNT(*) FROM review", [], |x| x.get(0))
        .unwrap();
    assert_eq!(reviews, 1, "the one rating was saved");
}

#[test]
pub(super) fn the_policy_guards_destructive_and_writing_commands() {
    let (vault, logs) = (sample_vault("ctl-policy"), temp_dir("ctl-policy-logs"));
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let refused = ask(&mut e, &format!("item delete {A}"));
    assert!(refused["error"].as_str().unwrap().contains("destructive"));
    assert!(vault.path.join("french/a.md").exists());
    e.policy.allow_destructive = true;
    let deleted = ask(&mut e, &format!("item delete {A}"));
    assert_eq!(deleted["ok"], true, "{deleted}");
    assert!(!vault.path.join("french/a.md").exists());
    e.policy = ControlPolicy {
        allow_write: false,
        allow_destructive: false,
    };
    let r = ask(&mut e, "item create note N");
    assert!(r["error"].as_str().unwrap().contains("read-only"));
    assert_eq!(ask(&mut e, "query type = note")["result"]["count"], 2);
    assert!(
        ask(&mut e, "screenshot x.png")["error"]
            .as_str()
            .unwrap()
            .contains("read-only")
    );
    e.policy.allow_write = true;
    let shot = ask(&mut e, "screenshot x.png");
    assert!(shot["error"].as_str().unwrap().contains("headless"));
}
