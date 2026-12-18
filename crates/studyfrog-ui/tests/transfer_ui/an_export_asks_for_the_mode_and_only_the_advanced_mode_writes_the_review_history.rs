use super::*;

#[test]
pub(super) fn an_export_asks_for_the_mode_and_only_the_advanced_mode_writes_the_review_history() {
    let (_v, mut model, mut worker) = opened("transfer-export");
    let r = Review {
        item: Uid(10),
        rating: Rating::Good,
        at: UnixMs(1_700_000_000_000),
        elapsed_days: 0.0,
    };
    insert_review(&worker.session.as_ref().unwrap().conn, &r).unwrap();
    let out = scratch("export");
    send(
        &mut model,
        &mut worker,
        t(TransferMsg::Open(Tab::Export, None)),
    );
    send(
        &mut model,
        &mut worker,
        t(TransferMsg::Destination(out.display().to_string())),
    );
    send(&mut model, &mut worker, t(TransferMsg::AskMode));
    assert!(
        model.state.transfer.choosing_mode,
        "the mode is asked before anything is written"
    );
    assert_eq!(std::fs::read_dir(&out).unwrap().count(), 0);
    send(&mut model, &mut worker, t(TransferMsg::Export));
    let zips: Vec<_> = std::fs::read_dir(&out).unwrap().flatten().collect();
    assert_eq!(zips.len(), 1);
    let files = read_zip(&std::fs::read(zips[0].path()).unwrap()).unwrap();
    let json = String::from_utf8(
        files
            .iter()
            .find(|(p, _)| p == "export.json")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    assert!(
        !json.contains("\"reviews\""),
        "the default mode has no scheduling"
    );
    assert!(
        model
            .state
            .transfer
            .status
            .as_deref()
            .unwrap()
            .starts_with("Exported to")
    );

    send(&mut model, &mut worker, t(TransferMsg::AskMode));
    send(&mut model, &mut worker, t(TransferMsg::Mode(true)));
    send(
        &mut model,
        &mut worker,
        t(TransferMsg::Scope(Some("french".into()))),
    );
    send(&mut model, &mut worker, t(TransferMsg::Export));
    let newest = std::fs::read_dir(&out)
        .unwrap()
        .flatten()
        .map(|e| e.path())
        .find(|p| p.to_string_lossy().contains("french"))
        .unwrap();
    let files = read_zip(&std::fs::read(newest).unwrap()).unwrap();
    let json = String::from_utf8(
        files
            .iter()
            .find(|(p, _)| p == "export.json")
            .unwrap()
            .1
            .clone(),
    )
    .unwrap();
    assert!(
        json.contains("\"reviews\"") && json.contains("\"good\""),
        "advanced includes the review history"
    );
    send(&mut model, &mut worker, t(TransferMsg::Format(Format::Csv)));
    send(&mut model, &mut worker, t(TransferMsg::Export));
    assert!(
        std::fs::read_dir(&out)
            .unwrap()
            .flatten()
            .any(|e| e.path().extension().is_some_and(|x| x == "csv"))
    );
    send(
        &mut model,
        &mut worker,
        t(TransferMsg::Format(Format::Toml)),
    );
    send(&mut model, &mut worker, t(TransferMsg::Export));
    assert!(
        std::fs::read_dir(&out)
            .unwrap()
            .flatten()
            .any(|e| e.path().extension().is_some_and(|x| x == "toml"))
    );
    send(&mut model, &mut worker, t(TransferMsg::Format(Format::Ron)));
    send(&mut model, &mut worker, t(TransferMsg::Export));
    assert!(
        std::fs::read_dir(&out)
            .unwrap()
            .flatten()
            .any(|e| e.path().extension().is_some_and(|x| x == "ron"))
    );
    send(
        &mut model,
        &mut worker,
        t(TransferMsg::Destination("/no/such/folder".into())),
    );
    send(&mut model, &mut worker, t(TransferMsg::Export));
    assert!(
        model
            .state
            .transfer
            .status
            .as_deref()
            .unwrap()
            .contains("choose a folder")
    );
    let _ = std::fs::remove_dir_all(&out);
}
