use super::*;

/// A byte count in words (decimal units, as Ollama reports sizes), or "unknown".
pub fn bytes_text(bytes: Option<u64>) -> String {
    match bytes {
        None => "unknown".to_owned(),
        Some(b) if b >= 1_000_000_000 => format!("{:.1} GB", b as f64 / 1e9),
        Some(b) if b >= 1_000_000 => format!("{:.0} MB", b as f64 / 1e6),
        Some(b) => format!("{b} B"),
    }
}

/// A yes, no or unknown answer in words.
pub(in super::super) fn yes_no(v: Option<bool>) -> &'static str {
    match v {
        Some(true) => "yes",
        Some(false) => "no",
        None => "unknown",
    }
}

/// The processor's line: the model, the cores and the instruction sets that matter for inference.
pub fn cpu_text(cpu: &CpuInfo) -> String {
    let model = cpu.model.as_deref().unwrap_or("unknown");
    let cores = cpu
        .logical_cores
        .map_or_else(|| "unknown".to_owned(), |n| n.to_string());
    format!(
        "{model}; {cores} logical cores; AVX2 {}, FMA {}, NEON {}",
        yes_no(cpu.avx2),
        yes_no(cpu.fma),
        yes_no(cpu.neon)
    )
}

/// One graphics card's line.
pub fn gpu_text(g: &GpuInfo) -> String {
    if g.shared {
        return format!("{}: shares this computer's memory", g.name);
    }
    match (g.vram_free, g.vram_total) {
        (Some(free), Some(total)) => {
            format!(
                "{}: {} free of {} video memory",
                g.name,
                bytes_text(Some(free)),
                bytes_text(Some(total))
            )
        }
        _ => format!("{}: video memory unknown", g.name),
    }
}

/// The audit, one line per item, then one line per probe note (which probe failed, and why).
pub fn audit(a: &Audit, ui: &mut egui::Ui) {
    let weak = palette_of(ui).text_weak;
    let disk = match &a.models_dir {
        Some(dir) => format!("{} free in {dir}", bytes_text(a.disk_free)),
        None => "unknown (no models folder)".to_owned(),
    };
    ui.label(RichText::new(format!("Processor: {}", cpu_text(&a.cpu))).color(weak));
    let free = bytes_text(a.ram_free);
    let total = bytes_text(a.ram_total);
    ui.label(RichText::new(format!("Memory: {free} free of {total}")).color(weak));
    if a.gpus.is_empty() {
        ui.label(RichText::new("Graphics card: none could be read").color(weak));
    }
    for g in &a.gpus {
        ui.label(RichText::new(format!("Graphics card: {}", gpu_text(g))).color(weak));
    }
    ui.label(RichText::new(format!("Disk for models: {disk}")).color(weak));
    for note in &a.notes {
        ui.label(RichText::new(note).color(weak));
    }
}

/// Where a model fits, in words.
pub fn fit_text(fit: Fit) -> &'static str {
    match fit {
        Fit::Video => "fits in video memory",
        Fit::Memory => "fits in memory (runs on the processor)",
        Fit::TooLarge => "too large for this computer",
        Fit::Unknown => "fit unknown",
    }
}

/// One suggestion: name, sizes, fit, whether installed, and the reason for its rank.
pub fn suggestion_line(s: &Suggestion, ui: &mut egui::Ui) {
    let pal = palette_of(ui);
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(format!("{}. {}", s.rank, s.name)).strong());
        kit::pill(
            ui,
            fit_text(s.fit),
            if studyfrog_service::ollama::fit::fits(s.fit) {
                pal.success
            } else {
                pal.text_weak
            },
        );
        if s.installed {
            kit::pill(ui, "installed", pal.accent);
        }
    });
    ui.label(
        RichText::new(format!(
            "{} {}, download {}, needs {} of memory",
            s.parameters,
            s.quantization,
            bytes_text(s.download_bytes),
            bytes_text(s.memory_bytes)
        ))
        .color(pal.text_weak),
    );
    ui.label(RichText::new(&s.reason).color(pal.text_weak));
}
