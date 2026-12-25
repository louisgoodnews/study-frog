//! Part 02 of the `ui-agent` entries of the key registry (EPIC-087).

use crate::registry::{KeyEntry, entry};

/// Registry entries of the `ui-agent` area (part 02).
pub const ENTRIES: &[KeyEntry] = &[
    entry("ui-agent-new-conn-model", "Model", "ui-agent"),
    entry(
        "ui-agent-new-conn-model-hint",
        "e.g. llama3.2 or gpt-4o",
        "ui-agent",
    ),
    entry(
        "ui-agent-new-conn-api-key",
        "API key (not needed for a local model)",
        "ui-agent",
    ),
    entry("ui-agent-new-conn-add", "Add connection", "ui-agent"),
    entry(
        "ui-agent-new-conn-add-hint",
        "Adds a connection to a service.",
        "ui-agent",
    ),
    entry("ui-agent-ollama-unknown", "unknown", "ui-agent"),
    entry("ui-agent-ollama-size-gb", "{ $n } GB", "ui-agent"),
    entry("ui-agent-ollama-size-mb", "{ $n } MB", "ui-agent"),
    entry("ui-agent-ollama-size-b", "{ $n } B", "ui-agent"),
    entry("ui-agent-ollama-yes", "yes", "ui-agent"),
    entry("ui-agent-ollama-no", "no", "ui-agent"),
    entry(
        "ui-agent-ollama-cpu-line",
        "{ $model }; { $cores } logical cores; AVX2 { $avx2 }, FMA { $fma }, NEON { $neon }",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-gpu-shared",
        "{ $name }: shares this computer's memory",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-gpu-vram",
        "{ $name }: { $free } free of { $total } video memory",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-gpu-unknown",
        "{ $name }: video memory unknown",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-disk-dir",
        "{ $free } free in { $dir }",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-disk-unknown",
        "unknown (no models folder)",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-processor",
        "Processor: { $cpu }",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-memory",
        "Memory: { $free } free of { $total }",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-gpu-none",
        "Graphics card: none could be read",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-gpu-line",
        "Graphics card: { $gpu }",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-disk-line",
        "Disk for models: { $disk }",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-fit-video",
        "fits in video memory",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-fit-memory",
        "fits in memory (runs on the processor)",
        "ui-agent",
    ),
    entry(
        "ui-agent-ollama-fit-too-large",
        "too large for this computer",
        "ui-agent",
    ),
];
