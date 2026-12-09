//! macOS hardware probes (`sysctl`, `vm_stat`, and `system_profiler SPDisplaysDataType -json`).
//!
//! Every probe that fails or yields no usable value records a note naming the probe.

use super::audit_mac_parse::parse_mac_displays;
use super::audit_parse::{mac_x86_flags, parse_number, parse_vm_stat_free};
use super::audit_types::{CpuInfo, GpuInfo};
use super::run::{run_reason, run_timeout};

/// Seconds a macOS probe command may take.
const PROBE_SECS: u64 = 3;

/// Read macOS processor, total/free memory, and GPU details.
pub fn mac_hardware(notes: &mut Vec<String>) -> (CpuInfo, Option<u64>, Option<u64>, Vec<GpuInfo>) {
    let arm =
        sysctl_text("hw.optional.arm64", notes, false).and_then(|t| parse_number(&t)) == Some(1);
    let mut cpu = if arm {
        CpuInfo {
            neon: Some(true),
            ..CpuInfo::default()
        }
    } else {
        let features = sysctl_text("machdep.cpu.features", notes, true).unwrap_or_default();
        let leaf7 = sysctl_text("machdep.cpu.leaf7_features", notes, false).unwrap_or_default();
        mac_x86_flags(&features, &leaf7)
    };
    cpu.model = sysctl_text("machdep.cpu.brand_string", notes, true)
        .map(|t| t.trim().to_owned())
        .filter(|s| !s.is_empty());
    cpu.logical_cores = sysctl_text("hw.ncpu", notes, true)
        .and_then(|t| parse_number(&t))
        .and_then(|n| u32::try_from(n).ok());
    let total = read_total_memory(notes);
    let free = read_free_memory(notes);
    let gpus = read_gpus(arm, notes);
    (cpu, total, free, gpus)
}

/// Run `sysctl -n <key>`, recording a note when a required probe fails.
fn sysctl_text(key: &str, notes: &mut Vec<String>, required: bool) -> Option<String> {
    match run_timeout("sysctl", &["-n", key], PROBE_SECS) {
        Ok(t) => Some(t),
        Err(e) => {
            if required {
                notes.push(format!(
                    "Hardware: sysctl {key} did not run ({}).",
                    run_reason(e)
                ));
            }
            None
        }
    }
}

/// Read `sysctl -n hw.memsize` in bytes.
fn read_total_memory(notes: &mut Vec<String>) -> Option<u64> {
    let text = sysctl_text("hw.memsize", notes, true)?;
    let total = parse_number(&text);
    if total.is_none() {
        notes.push("Memory: sysctl hw.memsize gave no total memory.".to_owned());
    }
    total
}

/// Read free physical memory from `vm_stat` in bytes.
fn read_free_memory(notes: &mut Vec<String>) -> Option<u64> {
    match run_timeout("vm_stat", &[], PROBE_SECS) {
        Ok(t) => {
            let free = parse_vm_stat_free(&t);
            if free.is_none() {
                notes.push("Memory: vm_stat gave no free memory.".to_owned());
            }
            free
        }
        Err(e) => {
            notes.push(format!("Memory: vm_stat did not run ({}).", run_reason(e)));
            None
        }
    }
}

/// Read GPU model(s) and shared/discrete memory from `system_profiler SPDisplaysDataType -json`.
fn read_gpus(arm: bool, notes: &mut Vec<String>) -> Vec<GpuInfo> {
    match run_timeout(
        "system_profiler",
        &["SPDisplaysDataType", "-json"],
        PROBE_SECS,
    ) {
        Ok(t) => {
            let gpus = parse_mac_displays(&t, arm);
            if gpus.is_empty() {
                notes.push(
                    "Graphics: system_profiler SPDisplaysDataType gave no GPU entries.".to_owned(),
                );
            }
            gpus
        }
        Err(e) => {
            notes.push(format!(
                "Graphics: system_profiler SPDisplaysDataType did not run ({}).",
                run_reason(e)
            ));
            Vec::new()
        }
    }
}
