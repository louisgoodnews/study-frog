#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The control protocol headless: commands in, replies out, the same state changes as the window.

use std::io::Cursor;

use serde_json::Value;
use studyfrog_ui::control_run::run_stdio;
use studyfrog_ui::exec::worker_with_host;
use studyfrog_ui::host::{Host, extensions_of};

fn replies(input: &str, config: &std::path::Path) -> Vec<Value> {
    let host = Host::default();
    let extensions = extensions_of(&host.registry);
    let worker = worker_with_host(Some(config.to_path_buf()), None, host);
    let mut out = Vec::new();
    run_stdio(Cursor::new(input.as_bytes()), &mut out, worker, extensions).unwrap();
    String::from_utf8(out)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

#[test]
fn navigation_and_state_replies_follow_each_command() {
    let base = std::env::temp_dir().join(format!("studyfrog-control-{}", std::process::id()));
    let (cfg, vault) = (base.join("cfg"), base.join("vault"));
    std::fs::create_dir_all(&cfg).unwrap();
    std::fs::create_dir_all(&vault).unwrap();
    let open = format!(
        "{{\"cmd\":\"open\",\"path\":{}}}",
        serde_json::to_string(&vault.display().to_string()).unwrap()
    );
    let input = format!(
        "{open}\n{{\"cmd\":\"nav\",\"screen\":\"settings\"}}\n{{\"cmd\":\"state\"}}\n{{\"cmd\":\"nav\",\"screen\":\"moon\"}}\n{{\"cmd\":\"quit\"}}\n{{\"cmd\":\"state\"}}\n"
    );
    let out = replies(&input, &cfg);
    assert_eq!(out.len(), 5, "the reply after quit is not sent");
    assert_eq!(out[2]["state"]["screen"], "settings");
    assert_eq!(out[3]["ok"], false);
    assert!(out[3]["error"].as_str().unwrap().contains("moon"));
    let _ = std::fs::remove_dir_all(&base);
}

#[test]
fn opening_a_folder_makes_it_the_vault() {
    let base = std::env::temp_dir().join(format!("studyfrog-control-open-{}", std::process::id()));
    let (cfg, vault) = (base.join("cfg"), base.join("My vault"));
    std::fs::create_dir_all(&cfg).unwrap();
    std::fs::create_dir_all(&vault).unwrap();
    let line = format!(
        "{{\"cmd\":\"open\",\"path\":{}}}\n",
        serde_json::to_string(&vault.display().to_string()).unwrap()
    );
    let out = replies(&line, &cfg);
    assert_eq!(out[0]["state"]["vault"]["name"], "My vault");
    let _ = std::fs::remove_dir_all(&base);
}
