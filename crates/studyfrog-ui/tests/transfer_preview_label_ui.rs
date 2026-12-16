#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Preview button of the import Source pane has a label of its own, apart from the Preview tab.

mod common;

use common::flow::{opened, send};
use common::views::harness;
use egui_kittest::kittest::Queryable;
use studyfrog_ui::effect::Effect;
use studyfrog_ui::library_bulk::LibraryEffect;
use studyfrog_ui::library_ui::LibraryMsg;
use studyfrog_ui::msg::Msg;
use studyfrog_ui::transfer_ui::{Tab, TransferJob, TransferMsg};

fn t(m: TransferMsg) -> Msg {
    Msg::Library(LibraryMsg::Transfer(m))
}

#[test]
fn the_preview_button_is_the_only_widget_labelled_preview() {
    let (_v, mut model, mut worker) = opened("transfer-preview-label");
    let dir = std::env::temp_dir().join(format!("studyfrog-preview-label-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("cards.csv");
    std::fs::write(&file, "stack,front,back\nfrench,Q,A\n").unwrap();
    send(
        &mut model,
        &mut worker,
        t(TransferMsg::Open(Tab::Import, None)),
    );
    send(
        &mut model,
        &mut worker,
        t(TransferMsg::Path(file.display().to_string())),
    );
    let mut h = harness(model);
    h.run_steps(5);
    assert_eq!(
        h.query_all_by_label("Preview").count(),
        1,
        "one exact Preview"
    );
    assert!(h.query_by_label("Preview pane").is_some(), "the tab");
    h.get_by_label("Preview").click();
    h.run_steps(5);
    let asked = h.state().1.iter().any(|e| {
        matches!(
            e,
            Effect::Library(LibraryEffect::Transfer(TransferJob::Preview(..)))
        )
    });
    assert!(asked, "the button asks for the preview: {:?}", h.state().1);
    let _ = std::fs::remove_dir_all(&dir);
}
