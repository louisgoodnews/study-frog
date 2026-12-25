use super::*;
use crate::model::ui_language::{LangState, label as tr, label_args as tra};
use std::borrow::Cow;

/// A byte count in words (decimal units, as Ollama reports sizes), or "unknown".
pub fn bytes_text(lang: &LangState, bytes: Option<u64>) -> String {
    let fmt = |k, n: String| tra(lang, k, &[("n", &n)]);
    match bytes {
        None => tr(lang, "ui-agent-ollama-unknown").into_owned(),
        Some(b) if b >= 1_000_000_000 => {
            fmt("ui-agent-ollama-size-gb", format!("{:.1}", b as f64 / 1e9))
        }
        Some(b) if b >= 1_000_000 => {
            fmt("ui-agent-ollama-size-mb", format!("{:.0}", b as f64 / 1e6))
        }
        Some(b) => fmt("ui-agent-ollama-size-b", b.to_string()),
    }
}

/// A yes, no or unknown answer in words.
pub(in super::super) fn yes_no<'a>(lang: &'a LangState, v: Option<bool>) -> Cow<'a, str> {
    let key = match v {
        Some(true) => "ui-agent-ollama-yes",
        Some(false) => "ui-agent-ollama-no",
        None => "ui-agent-ollama-unknown",
    };
    tr(lang, key)
}

/// The processor's line: the model, the cores and the instruction sets that matter for inference.
pub fn cpu_text(lang: &LangState, cpu: &CpuInfo) -> String {
    let unk = tr(lang, "ui-agent-ollama-unknown");
    let model = cpu.model.as_deref().unwrap_or(unk.as_ref());
    let cores = cpu
        .logical_cores
        .map_or_else(|| unk.to_string(), |n| n.to_string());
    let (a, f, n) = (
        yes_no(lang, cpu.avx2),
        yes_no(lang, cpu.fma),
        yes_no(lang, cpu.neon),
    );
    let args = [
        ("model", model),
        ("cores", &cores),
        ("avx2", &a),
        ("fma", &f),
        ("neon", &n),
    ];
    tra(lang, "ui-agent-ollama-cpu-line", &args)
}

/// One graphics card's line.
pub fn gpu_text(lang: &LangState, g: &GpuInfo) -> String {
    if g.shared {
        return tra(lang, "ui-agent-ollama-gpu-shared", &[("name", &g.name)]);
    }
    match (g.vram_free, g.vram_total) {
        (Some(free), Some(total)) => {
            let (f, t) = (bytes_text(lang, Some(free)), bytes_text(lang, Some(total)));
            tra(
                lang,
                "ui-agent-ollama-gpu-vram",
                &[("name", &g.name), ("free", &f), ("total", &t)],
            )
        }
        _ => tra(lang, "ui-agent-ollama-gpu-unknown", &[("name", &g.name)]),
    }
}

/// The audit, one line per item, then one line per probe note (which probe failed, and why).
pub fn audit(lang: &LangState, a: &Audit, ui: &mut egui::Ui) {
    let weak = palette_of(ui).text_weak;
    let show = |ui: &mut egui::Ui, s: String| ui.label(RichText::new(s).color(weak));
    let one = |ui: &mut egui::Ui, k, p, v: &str| show(ui, tra(lang, k, &[(p, v)]));
    let disk = match &a.models_dir {
        Some(dir) => tra(
            lang,
            "ui-agent-ollama-disk-dir",
            &[("free", &bytes_text(lang, a.disk_free)), ("dir", dir)],
        ),
        None => tr(lang, "ui-agent-ollama-disk-unknown").into_owned(),
    };
    one(
        ui,
        "ui-agent-ollama-processor",
        "cpu",
        &cpu_text(lang, &a.cpu),
    );
    let (free, total) = (bytes_text(lang, a.ram_free), bytes_text(lang, a.ram_total));
    show(
        ui,
        tra(
            lang,
            "ui-agent-ollama-memory",
            &[("free", &free), ("total", &total)],
        ),
    );
    if a.gpus.is_empty() {
        show(ui, tr(lang, "ui-agent-ollama-gpu-none").into_owned());
    }
    for g in &a.gpus {
        one(ui, "ui-agent-ollama-gpu-line", "gpu", &gpu_text(lang, g));
    }
    one(ui, "ui-agent-ollama-disk-line", "disk", &disk);
    for note in &a.notes {
        ui.label(RichText::new(note).color(weak));
    }
}

/// Where a model fits, in words.
pub fn fit_text(lang: &LangState, fit: Fit) -> Cow<'_, str> {
    let key = match fit {
        Fit::Video => "ui-agent-ollama-fit-video",
        Fit::Memory => "ui-agent-ollama-fit-memory",
        Fit::TooLarge => "ui-agent-ollama-fit-too-large",
        Fit::Unknown => "ui-agent-ollama-fit-unknown",
    };
    tr(lang, key)
}

/// One suggestion: name, sizes, fit, whether installed, and the reason for its rank.
pub fn suggestion_line(lang: &LangState, s: &Suggestion, ui: &mut egui::Ui) {
    let pal = palette_of(ui);
    let color = if studyfrog_service::ollama::fit::fits(s.fit) {
        pal.success
    } else {
        pal.text_weak
    };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("{}. {}", s.rank, s.name)).strong());
        kit::pill(ui, &fit_text(lang, s.fit), color);
        if s.installed {
            kit::pill(ui, &tr(lang, "ui-agent-ollama-installed-badge"), pal.accent);
        }
    });
    let (dl, mem) = (
        bytes_text(lang, s.download_bytes),
        bytes_text(lang, s.memory_bytes),
    );
    let args = [
        ("params", s.parameters.as_str()),
        ("quant", &s.quantization),
        ("download", &dl),
        ("memory", &mem),
    ];
    let meta = tra(lang, "ui-agent-ollama-suggestion-meta", &args);
    ui.label(RichText::new(meta).color(pal.text_weak));
    ui.label(RichText::new(&s.reason).color(pal.text_weak));
}
