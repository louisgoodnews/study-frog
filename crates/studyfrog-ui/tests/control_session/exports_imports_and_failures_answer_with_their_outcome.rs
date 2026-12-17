use super::*;

#[test]
pub(super) fn exports_imports_and_failures_answer_with_their_outcome() {
    let (vault, logs) = (sample_vault("ctl-xfer"), temp_dir("ctl-xfer-logs"));
    let out = temp_dir("ctl-xfer-out");
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let r = ask(
        &mut e,
        &format!("export csv {} --stack french", out.path.display()),
    );
    assert_eq!(r["ok"], true, "{r}");
    let csv = std::fs::read_dir(&out.path)
        .unwrap()
        .flatten()
        .next()
        .unwrap()
        .path();
    let r = ask(&mut e, &format!("import {} --stack french", csv.display()));
    assert_eq!(r["ok"], true, "{r}");
    assert!(
        r["result"]["notice"]["text"]
            .as_str()
            .unwrap()
            .starts_with("Imported")
    );
    assert!(r["result"]["import"]["created"].is_number(), "{r}");
    assert_eq!(r["result"]["import"]["left_out"], serde_json::json!([]));
    let r = ask(&mut e, "import /no/such/file.csv");
    assert_eq!(r["ok"], false, "{r}");
    let missing = ask(&mut e, "item open 0000000000000000000000000Z");
    assert_eq!(missing["ok"], false, "{missing}");
    assert!(ask(&mut e, "stack settings french")["result"]["folder"] == "french");
}

#[test]
pub(super) fn logs_are_read_by_level_and_failures_are_logged_as_control_entries() {
    let (vault, logs) = (sample_vault("ctl-logs"), temp_dir("ctl-logs-logs"));
    let mut e = engine(&vault.path, &logs.path, policy_default());
    let input = "item create note Hello --stack french\nitem create card Title --text Front --answer Back\nclose\nnav nowhere\nlogs --tail 10\nlogs --level warn\nlogs --tail 1\n";
    let r = session(&mut e, &logs.path, input);
    assert!(
        r[1]["error"].as_str().unwrap().contains("Choose the stack"),
        "{}",
        r[1]
    );
    assert_eq!(
        r[2]["result"]["modal"],
        Value::Null,
        "close closed the dialog"
    );
    let r = &r[4..];
    let entries = |i: usize| r[i]["result"]["entries"].as_array().unwrap().clone();
    let all = entries(0);
    assert!(
        all.iter()
            .any(|x| x["source"] == "notice" && x["message"] == "Created \"Hello\".")
    );
    assert!(
        all.iter()
            .any(|x| x["source"] == "control" && x["level"] == "warn")
    );
    assert!(entries(1).iter().all(|x| x["level"] != "info"));
    assert_eq!(entries(2).len(), 1);
    assert_eq!(r[0]["result"]["following"], false);
}
