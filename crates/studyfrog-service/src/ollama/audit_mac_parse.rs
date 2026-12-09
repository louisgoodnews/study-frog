//! Pure parsers for macOS `system_profiler SPDisplaysDataType -json` GPU and VRAM output.

use serde_json::Value;

use super::audit_types::GpuInfo;

/// Bytes in one kibibyte.
const KIB: u64 = 1024;
/// Bytes in one mebibyte.
const MIB: u64 = 1024 * KIB;
/// Bytes in one gibibyte.
const GIB: u64 = 1024 * MIB;

/// Parse `system_profiler SPDisplaysDataType -json` into [`GpuInfo`] entries.
///
/// Apple Silicon GPUs (and shared-memory integrated GPUs without discrete VRAM) are marked
/// `shared: true` with `vram_total: None` so the fit rule uses system memory rather than
/// separate video memory.
pub fn parse_mac_displays(text: &str, arm: bool) -> Vec<GpuInfo> {
    let Ok(root) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    let Some(items) = root.get("SPDisplaysDataType").and_then(Value::as_array) else {
        return Vec::new();
    };
    items
        .iter()
        .filter_map(|entry| parse_display_entry(entry, arm))
        .collect()
}

/// Parse one GPU object from `SPDisplaysDataType`.
fn parse_display_entry(entry: &Value, arm: bool) -> Option<GpuInfo> {
    let model = str_field(entry, "sppci_model").or_else(|| str_field(entry, "_name"))?;
    let cores = cores_field(entry);
    let name = match cores {
        Some(c) => format!("{model} ({c} cores)"),
        None => model.to_owned(),
    };
    let is_apple = arm
        || model.starts_with("Apple")
        || str_field(entry, "spdisplays_vendor").is_some_and(|v| v.contains("Apple"));
    let has_shared = entry.get("spdisplays_vram_shared").is_some();
    let discrete_vram = str_field(entry, "spdisplays_vram").and_then(parse_vram_size);
    let shared = is_apple || (has_shared && discrete_vram.is_none());
    let vram_total = if shared { None } else { discrete_vram };
    Some(GpuInfo {
        name,
        vram_total,
        vram_free: None,
        shared,
    })
}

/// Read a trimmed, non-empty string field from a JSON object.
fn str_field<'a>(entry: &'a Value, key: &str) -> Option<&'a str> {
    entry
        .get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// Read `sppci_cores` whether `system_profiler` emits it as a string or integer.
fn cores_field(entry: &Value) -> Option<String> {
    match entry.get("sppci_cores")? {
        Value::String(s) => {
            let t = s.trim();
            (!t.is_empty()).then(|| t.to_owned())
        }
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// Parse a VRAM string like `"4 GB"`, `"1536 MB"`, or `"8 GiB"` into bytes.
pub fn parse_vram_size(text: &str) -> Option<u64> {
    let mut parts = text.split_whitespace();
    let count: u64 = parts.next()?.parse().ok()?;
    let unit = parts.next().unwrap_or("");
    let mult = match unit.to_ascii_lowercase().as_str() {
        "gb" | "gib" => GIB,
        "mb" | "mib" => MIB,
        "kb" | "kib" => KIB,
        "" => 1,
        _ => return None,
    };
    count.checked_mul(mult)
}
