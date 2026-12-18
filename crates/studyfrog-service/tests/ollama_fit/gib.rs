use super::*;

pub(super) const GIB: u64 = 1024 * 1024 * 1024;

pub(super) fn model(name: &str, params: u32, need: Option<u64>) -> CatalogModel {
    CatalogModel {
        name: name.to_owned(),
        parameters: format!("{params}M"),
        parameters_millions: params,
        quantization: "Q4_K_M".to_owned(),
        download_bytes: need.map(|n| n / 2),
        memory_bytes: need,
    }
}

pub(super) fn audit(ram_free: Option<u64>, gpus: Vec<GpuInfo>) -> Audit {
    Audit {
        os: Os::Linux,
        ram_free,
        gpus,
        ..Audit::default()
    }
}

#[test]
pub(super) fn fit_uses_video_memory_when_the_model_fits_there() {
    assert_eq!(
        fit_of(Some(4 * GIB), Some(8 * GIB), Some(2 * GIB)),
        Fit::Video
    );
}

#[test]
pub(super) fn fit_falls_back_to_free_memory_then_too_large() {
    assert_eq!(
        fit_of(Some(4 * GIB), Some(2 * GIB), Some(12 * GIB)),
        Fit::Memory
    );
    assert_eq!(fit_of(Some(4 * GIB), None, Some(3 * GIB)), Fit::TooLarge);
}

#[test]
pub(super) fn a_model_with_unknown_size_never_fits() {
    assert_eq!(fit_of(None, Some(100 * GIB), Some(100 * GIB)), Fit::Unknown);
}

#[test]
pub(super) fn unknown_free_memory_is_unknown_fit() {
    assert_eq!(fit_of(Some(GIB), None, None), Fit::Unknown);
}

#[test]
pub(super) fn headroom_keeps_a_model_that_would_fill_the_memory_out() {
    // 1000 MiB free: 80 percent is usable, so a 900 MiB model does not fit.
    let free = 1000 * 1024 * 1024;
    assert_eq!(
        fit_of(Some(900 * 1024 * 1024), None, Some(free)),
        Fit::TooLarge
    );
    assert_eq!(
        fit_of(Some(700 * 1024 * 1024), None, Some(free)),
        Fit::Memory
    );
}

#[test]
pub(super) fn shared_gpu_memory_is_not_video_memory() {
    let gpus = vec![GpuInfo {
        name: "Apple GPU".into(),
        vram_total: None,
        vram_free: None,
        shared: true,
    }];
    assert_eq!(vram_free_of(&gpus), None);
}

#[test]
pub(super) fn ranking_puts_fitting_models_first_then_installed_then_larger() {
    let catalog = vec![
        model("big", 7000, Some(9 * GIB)),
        model("small", 1000, Some(GIB)),
        model("mid", 3000, Some(3 * GIB)),
        model("unknown", 500, None),
    ];
    let a = audit(Some(16 * GIB), Vec::new());
    let installed = vec![Installed {
        name: "small".into(),
        size_bytes: None,
        parameter_size: None,
        quantization: None,
    }];
    let ranked = rank(&catalog, &a, &installed);
    let names: Vec<&str> = ranked.iter().map(|s| s.name.as_str()).collect();
    assert_eq!(names, ["small", "big", "mid", "unknown"]);
    assert_eq!(ranked[0].rank, 1);
    assert!(ranked[0].installed);
    assert_eq!(ranked[3].fit, Fit::Unknown);
    assert!(!studyfrog_service::ollama::fit::fits(ranked[3].fit));
}

#[test]
pub(super) fn ranking_follows_the_audit_when_memory_is_small() {
    let catalog = vec![
        model("big", 7000, Some(9 * GIB)),
        model("tiny", 500, Some(GIB)),
    ];
    let ranked = rank(&catalog, &audit(Some(2 * GIB), Vec::new()), &[]);
    assert_eq!(ranked[0].name, "tiny");
    assert_eq!(ranked[1].fit, Fit::TooLarge);
    assert!(ranked[1].reason.contains("Needs more memory"));
}

#[test]
pub(super) fn the_builtin_catalog_parses_and_every_entry_has_sizes() {
    let catalog = builtin_catalog().expect("the shipped catalog parses");
    assert!(catalog.len() >= 8);
    assert!(
        catalog
            .iter()
            .all(|m| m.download_bytes.is_some() && m.memory_bytes.is_some())
    );
}

#[test]
pub(super) fn a_catalog_entry_without_a_name_is_refused() {
    let bad = "[[model]]\nname = \" \"\nparameters = \"1B\"\nparameters_millions = 1000\nquantization = \"Q4\"\n";
    assert!(parse_catalog(bad).is_err());
    assert!(parse_catalog("[[model]]\nname = \"x\"\nbogus = 1\n").is_err());
}
