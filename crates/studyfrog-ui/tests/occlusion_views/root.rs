use super::*;

pub(super) fn root() -> String {
    let dir = std::env::temp_dir().join(format!("studyfrog-occ-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("assets")).unwrap();
    image::RgbaImage::from_pixel(400, 300, image::Rgba([200, 220, 240, 255]))
        .save(dir.join("assets/brain.png"))
        .unwrap();
    dir.display().to_string()
}

pub(super) fn with_vault(mut m: Model, root: &str) -> Model {
    let mut v = info();
    v.root = root.into();
    m.state.vault = Some(v);
    m
}

pub(super) fn settle(h: &mut egui_kittest::Harness<'_, common::views::App>) {
    egui_extras::install_image_loaders(&h.ctx);
    for _ in 0..8 {
        h.run_steps(2);
        std::thread::sleep(std::time::Duration::from_millis(30));
    }
}

pub(super) fn card_page(root: &str) -> Model {
    let text = "---\nid: 0000000000000000000000000A\nkind: card\ntitle: Brain\n---\n![brain](assets/brain.png)\n???\n\n";
    let doc = studyfrog_md::parse::parse_doc(text).unwrap();
    let mut m = with_vault(open_model(), root);
    let loaded = LoadedDoc {
        path: "s/brain.md".into(),
        doc,
        hash: 1,
    };
    apply(
        &mut m,
        Msg::Editor(MsgEditor::DocumentLoaded(Uid(0xA), Ok(loaded))),
    );
    m
}
