use super::*;

/// The touch minimum of DEC-0008, in points.
pub(super) const TOUCH_MIN: f32 = 44.0;

/// The viewer's own controls by accessible name: the header, the notes row, the ink row, the More
/// menu and its Panels submenu. The colour swatches are named "Colour ...", the search field starts
/// with "Find in this PDF".
pub(super) const VIEWER_NAMES: [&str; 25] = [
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

pub(super) fn is_viewer_control(name: &str) -> bool {
    VIEWER_NAMES.contains(&name)
        || name.starts_with("Colour ")
        || name.starts_with("Find in this PDF")
}

pub(super) fn viewer(label: &str) -> (TempDir, Model, Worker) {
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
pub(super) fn touch_once(h: &mut Harness<'static, App>) {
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
pub(super) fn all_controls(h: &Harness<'static, App>) -> Vec<(String, f32, f32)> {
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
pub(super) fn controls(h: &Harness<'static, App>) -> Vec<(String, f32, f32)> {
    all_controls(h)
        .into_iter()
        .filter(|(n, _, _)| is_viewer_control(n))
        .collect()
}

#[test]
pub(super) fn a_remembered_touch_starts_a_fresh_viewer_in_the_touch_layout() {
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
