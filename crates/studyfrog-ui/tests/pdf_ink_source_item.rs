#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0267 criterion 3: a note saved from PDF handwriting shows "Open source (<pdf>, page <N>)" in the
//! item editor, and clicking it navigates back to that PDF and page.

#[path = "common/mod.rs"]
mod common;
#[path = "../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;

use std::fs;

use common::{run_to_idle, temp_dir};
use eframe::egui;
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use studyfrog_config::pdf_ink::{InkPoint, Stroke};
use studyfrog_service::create::IdSource;
use studyfrog_service::pdf_ink::save_ink;
use studyfrog_service::pdf_ink_note::{InkNoteRequest, note_from_ink};
use studyfrog_service::session::open_vault;
use studyfrog_ui::effect::{Effect, EffectVault};
use studyfrog_ui::exec::worker_new;
use studyfrog_ui::model::{Model, apply, frame};
use studyfrog_ui::msg::{Msg, MsgBrowse};
use studyfrog_ui::state::Screen;

#[test]
fn handwriting_note_shows_open_source_in_item_editor_and_opens_the_pdf_page() {
    let dir = temp_dir("ink-source-item");
    fs::create_dir_all(dir.path.join("bio")).unwrap();
    fs::write(
        dir.path.join("bio/_stack.md"),
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: Bio\n---\n",
    )
    .unwrap();
    fs::write(dir.path.join("bio/three.pdf"), pdfmake::three()).unwrap();

    let (mut session, _) = open_vault(dir.path.to_str().unwrap()).unwrap();
    save_ink(
        &session,
        "bio/three.pdf",
        &[Stroke {
            id: 1,
            page: 1,
            color: "black".into(),
            width: 1.5,
            points: vec![
                InkPoint {
                    x: 90.0,
                    y: 170.0,
                    ms: None,
                },
                InkPoint {
                    x: 130.0,
                    y: 120.0,
                    ms: None,
                },
            ],
            pointer: None,
        }],
        3,
    )
    .unwrap();
    let (_, made) = note_from_ink(
        &mut session,
        &InkNoteRequest {
            pdf: "bio/three.pdf",
            page: 1,
            text: "Die Zelle teilt sich.",
            folder: "bio",
            recogniser: Some("TrOCR German handwritten (fhswf/TrOCR_german_handwritten)"),
        },
        IdSource {
            now_ms: 1_800_000_000_000,
            random: [9; 10],
        },
    )
    .unwrap();
    drop(session);

    let mut model = Model::default();
    let mut worker = worker_new(None);
    run_to_idle(
        &mut model,
        &mut worker,
        vec![Effect::Vault(EffectVault::OpenVault(
            dir.path.display().to_string(),
        ))],
    );
    let fx = apply(
        &mut model,
        Msg::Browse(MsgBrowse::OpenItem(made.uid.unwrap())),
    );
    run_to_idle(&mut model, &mut worker, fx);
    assert_eq!(model.state.screen, Screen::Editor);

    let mut h = Harness::builder()
        .allow_missing_glyphs()
        .with_size(egui::vec2(1000.0, 720.0))
        .build_ui_state(
            |ui, (model, effects): &mut (Model, Vec<Effect>)| effects.extend(frame(model, ui)),
            (model, Vec::new()),
        );
    h.run_steps(2);
    let link = h.get_by_label("Open source (bio/three.pdf, page 2)");
    link.click();
    h.run_steps(2);

    let model = &h.state().0;
    assert_eq!(model.state.screen, Screen::Pdf);
    let pdf = model.state.pdf.as_ref().unwrap();
    assert_eq!(pdf.path, "bio/three.pdf");
    assert_eq!(pdf.page, 1);
}
