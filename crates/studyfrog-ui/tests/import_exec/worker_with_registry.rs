use super::*;

pub(super) fn worker_with_registry() -> (TempDir, Worker) {
    let vault = sample_vault("import");
    let mut w = worker_with_host(
        None,
        None,
        Host {
            registry: registry(),
            ..Host::default()
        },
    );
    execute(
        &mut w,
        Effect::Vault(EffectVault::OpenVault(vault.path.display().to_string())),
        NOW_NS,
    );
    (vault, w)
}

#[test]
pub(super) fn the_executor_imports_a_file_with_the_importer_for_its_extension() {
    let (_vault, mut w) = worker_with_registry();
    let dir = temp_dir("import-files");
    let good = dir.path.join("deck.CSV");
    fs::write(&good, "Hola,Hello\nAdios,Bye\n").unwrap();
    let msgs = execute(
        &mut w,
        Effect::Import(EffectImport::ImportFile {
            folder: "french".into(),
            path: good.display().to_string(),
        }),
        NOW_NS,
    );
    let Msg::Import(MsgImport::Imported(Ok(out))) = &msgs[0] else {
        panic!("{:?}", msgs[0])
    };
    assert_eq!(out.report.created, 2);
    assert_eq!(
        out.info.overview.stacks[0].cards, 4,
        "the sample stack had two cards"
    );

    let broken = dir.path.join("bad.csv");
    fs::write(&broken, "fine,ok\nno comma here\n").unwrap();
    let msgs = execute(
        &mut w,
        Effect::Import(EffectImport::ImportFile {
            folder: "french".into(),
            path: broken.display().to_string(),
        }),
        NOW_NS,
    );
    assert!(
        matches!(&msgs[0], Msg::Import(MsgImport::Imported(Err(e))) if e.contains("Comma lines") && e.contains("line 2")),
        "{:?}",
        msgs[0]
    );

    let other = dir.path.join("deck.pdf");
    fs::write(&other, "x").unwrap();
    let msgs = execute(
        &mut w,
        Effect::Import(EffectImport::ImportFile {
            folder: "french".into(),
            path: other.display().to_string(),
        }),
        NOW_NS,
    );
    assert!(
        matches!(&msgs[0], Msg::Import(MsgImport::Imported(Err(e))) if e.contains("known: csv")),
        "{:?}",
        msgs[0]
    );
    let msgs = execute(
        &mut w,
        Effect::Import(EffectImport::ImportFile {
            folder: "french".into(),
            path: "/nonexistent/deck.csv".into(),
        }),
        NOW_NS,
    );
    assert!(matches!(&msgs[0], Msg::Import(MsgImport::Imported(Err(_)))));
}

#[test]
pub(super) fn the_executor_expands_a_card_type_and_explains_its_refusals() {
    let (_vault, mut w) = worker_with_registry();
    let make = |source: &str, type_id: &str| {
        Effect::Import(EffectImport::CreateFromType {
            folder: "french".into(),
            type_id: type_id.into(),
            source: source.into(),
        })
    };
    let msgs = execute(&mut w, make("bonjour", "twice"), NOW_NS);
    let Msg::Import(MsgImport::Imported(Ok(out))) = &msgs[0] else {
        panic!("{:?}", msgs[0])
    };
    assert_eq!(out.report.created, 2);
    let msgs = execute(&mut w, make("no!", "twice"), NOW_NS);
    assert!(
        matches!(&msgs[0], Msg::Import(MsgImport::Imported(Err(e))) if e.contains("Two cards") && e.contains("exclamation"))
    );
    let msgs = execute(&mut w, make("x", "missing"), NOW_NS);
    assert!(
        matches!(&msgs[0], Msg::Import(MsgImport::Imported(Err(e))) if e.contains("not available"))
    );
}
