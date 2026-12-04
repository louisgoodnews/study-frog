use super::*;
use crate::effect::EffectVault;
use crate::msg::MsgVault;

fn transfer(m: TransferMsg) -> Msg {
    Msg::Library(LibraryMsg::Transfer(m))
}

#[test]
fn an_effect_is_named_by_its_variants_without_its_data() {
    let big = Effect::Vault(EffectVault::OpenVault("x".repeat(10_000)));
    assert_eq!(effect_label(&big), "OpenVault");
    let csv = Effect::Library(crate::library_bulk::LibraryEffect::Transfer(
        crate::transfer_types::TransferJob::ReportCsv(true),
    ));
    assert_eq!(effect_label(&csv), "Library.Transfer.ReportCsv");
}

#[test]
fn failures_exports_and_slow_effects_become_lines_and_quiet_ones_none() {
    let failed = [Msg::Vault(MsgVault::VaultOpened(Err(
        "no such folder".into()
    )))];
    let lines = worker_events("OpenVault", &failed, 5);
    assert_eq!(
        lines,
        [(
            LogLevel::Warn,
            "OpenVault failed: no such folder".to_owned()
        )]
    );
    let written = [transfer(TransferMsg::Exported(Ok(
        "/v/exports/a.csv".into()
    )))];
    let lines = worker_events("Library", &written, 5);
    assert_eq!(
        lines[0],
        (
            LogLevel::Info,
            "export written to /v/exports/a.csv".to_owned()
        )
    );
    let slow = worker_events("Pdf.Render", &[], SLOW_MS + 1);
    assert_eq!(slow[0].0, LogLevel::Warn);
    assert!(slow[0].1.contains("took"));
    assert!(worker_events("LoadLibrary", &[Msg::Vault(MsgVault::Tick)], 3).is_empty());
}

#[test]
fn a_refused_import_is_one_warning_with_the_reason() {
    let refused = transfer(TransferMsg::Imported(Err("bad file".into())));
    let lines = worker_events("Library", &[refused], 1);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].1.contains("bad file"));
}
