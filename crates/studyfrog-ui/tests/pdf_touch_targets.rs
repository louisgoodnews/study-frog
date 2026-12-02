#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! STORY-0265 criterion 6 and DEC-0008: in the touch layout every control of the PDF viewer is at
//! least 44 pt high and wide; the desktop layout keeps the density height. The controls are read
//! from the accessibility tree of the real frame, so the size is what is painted.
use studyfrog_ui::effect::EffectVault;

mod common;
#[path = "../../studyfrog-pdf/tests/common/mod.rs"]
mod pdfmake;

use std::fs;

use common::views::{App, harness};
use common::{NOW_NS, TempDir, run_to_idle, temp_dir};
use eframe::egui::{Event, Pos2, Role, TouchDeviceId, TouchId, TouchPhase};
use egui_kittest::Harness;
use egui_kittest::kittest::{NodeT, Queryable};
use studyfrog_ui::effect::Effect;
use studyfrog_ui::exec::{Worker, worker_new};
use studyfrog_ui::model::{Model, apply};
use studyfrog_ui::msg::Msg;
use studyfrog_ui::pdf_types::PdfMsg;

/// The touch minimum of DEC-0008, in points.
const TOUCH_MIN: f32 = 44.0;

/// The viewer's own controls by accessible name: the header, the notes row, the ink row, the More
/// menu and its Panels submenu. The colour swatches are named "Colour ...", the search field starts
/// with "Find in this PDF".
const VIEWER_NAMES: [&str; 25] = [
    "Previous",
    "Next",
    "More…",
    "Back to library",
    "Zoom in",
    "Zoom out",
    "Fit width",
    "Fit page",
    "Previous hit",
    "Next hit",
    "Copy selection",
    "Arrange pages ...",
    "Panels…",
    "Outline",
    "Pages",
    "Notes",
    "Extract",
    "Hide",
    "Highlight selection",
    "Place note",
    "Write",
    "Erase",
    "Undo",
    "Clear page",
    "Page number",
];

fn is_viewer_control(name: &str) -> bool {
    VIEWER_NAMES.contains(&name)
        || name.starts_with("Colour ")
        || name.starts_with("Find in this PDF")
}

fn viewer(label: &str) -> (TempDir, Model, Worker) {
    let dir = temp_dir(label);
    fs::create_dir_all(dir.path.join("bio")).unwrap();
    fs::write(
        dir.path.join("bio/_stack.md"),
        "---\nid: 00000000000000000000000001\nkind: stack\ntitle: Bio\n---\n",
    )
    .unwrap();
    fs::write(dir.path.join("bio/three.pdf"), pdfmake::three()).unwrap();
    let mut model = Model::default();
    let mut worker = worker_new(None);
    run_to_idle(
        &mut model,
        &mut worker,
        vec![Effect::Vault(EffectVault::OpenVault(
            dir.path.display().to_string(),
        ))],
    );
    studyfrog_service::pdfs::index_pdfs_fully(worker.session.as_mut().unwrap(), NOW_NS).unwrap();
    let fx = apply(
        &mut model,
        Msg::Pdf(PdfMsg::Open("bio/three.pdf".into(), 1)),
    );
    run_to_idle(&mut model, &mut worker, fx);
    (dir, model, worker)
}

/// One finger touches an empty part of the window, so the touch layout switches on for the session.
fn touch_once(h: &mut Harness<'static, App>) {
    let pos = Pos2::new(990.0, 700.0);
    for phase in [TouchPhase::Start, TouchPhase::End] {
        h.event(Event::Touch {
            device_id: TouchDeviceId(1),
            id: TouchId(1),
            phase,
            pos,
            force: None,
        });
        h.run_steps(1);
    }
    h.run_steps(2);
}

/// Every named button, menu item, text field and spin button in the window, as (name, width, height).
fn all_controls(h: &Harness<'static, App>) -> Vec<(String, f32, f32)> {
    [
        Role::Button,
        Role::MenuItem,
        Role::TextInput,
        Role::SpinButton,
    ]
    .into_iter()
    .flat_map(|role| h.query_all(egui_kittest::kittest::by().role(role)))
    .map(|node| {
        let r = node.rect();
        let name = node.accesskit_node().label().unwrap_or_default();
        (name, r.width(), r.height())
    })
    .collect()
}

/// The viewer's controls, as (name, width, height) in points.
fn controls(h: &Harness<'static, App>) -> Vec<(String, f32, f32)> {
    all_controls(h)
        .into_iter()
        .filter(|(n, _, _)| is_viewer_control(n))
        .collect()
}

#[test]
fn a_remembered_touch_starts_a_fresh_viewer_in_the_touch_layout() {
    // BUG-0063, DEC-0011: with touch_seen stored, the viewer is in the touch layout with no touch.
    let (_d, mut model, _w) = viewer("touch-remembered");
    model.state.app.touch_seen = true;
    let mut h = harness(model);
    h.run_steps(3);
    let (_, w, ht) = controls(&h)
        .into_iter()
        .find(|(n, _, _)| n == "Previous")
        .expect("the Previous button is shown");
    assert!(
        w >= TOUCH_MIN && ht >= TOUCH_MIN,
        "Previous is {w} x {ht} pt"
    );
}

#[test]
fn touch_layout_every_viewer_control_is_at_least_44_points() {
    let (_d, model, _w) = viewer("touch-targets");
    let mut h = harness(model);
    touch_once(&mut h);
    h.get_by_label("More…").click();
    h.run_steps(3);
    h.get_by_label("Panels…").click();
    h.run_steps(3);

    let shown = controls(&h);
    assert!(
        shown.len() >= 30,
        "the viewer shows its controls: {shown:?}"
    );
    for (name, w, ht) in &shown {
        assert!(
            *w >= TOUCH_MIN && *ht >= TOUCH_MIN,
            "touch layout: {name:?} is {w} x {ht} pt, below {TOUCH_MIN} pt"
        );
    }
}

#[test]
fn desktop_layout_keeps_the_density_height() {
    let (_d, model, _w) = viewer("desktop-targets");
    let mut h = harness(model);
    h.run_steps(3);

    let previous = controls(&h)
        .into_iter()
        .find(|(n, _, _)| n == "Previous")
        .expect("the Previous button is shown")
        .2;
    assert!(
        previous < TOUCH_MIN,
        "without touch the button keeps its density height, not {previous} pt"
    );
}

#[test]
fn desktop_layout_colour_swatches_are_24_points() {
    // BUG-0062: DEC-0008 sets a 24 pt floor for controls; the desktop swatches were 22 pt.
    let (_d, model, _w) = viewer("desktop-swatches");
    let mut h = harness(model);
    h.run_steps(3);

    let swatches: Vec<(String, f32, f32)> = controls(&h)
        .into_iter()
        .filter(|(n, _, _)| n.starts_with("Colour "))
        .collect();
    assert!(
        swatches.len() >= 5,
        "the viewer shows its colour swatches: {swatches:?}"
    );
    for (name, w, ht) in &swatches {
        assert!(
            (*w - 24.0).abs() < 0.5 && (*ht - 24.0).abs() < 0.5,
            "desktop layout: {name:?} is {w} x {ht} pt, not 24 pt"
        );
    }
}
