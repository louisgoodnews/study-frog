//! The Windows probes: total and free memory from `Win32_OperatingSystem` through PowerShell, and the
//! NVIDIA cards through `nvidia-smi`. AMD and Intel video memory is not read here, so those cards
//! stay unknown, and the audit says so.

use super::audit_gpu::nvidia_gpus;
use super::audit_parse::parse_windows_memory;
use super::audit_types::{CpuInfo, GpuInfo};
use super::run::{run_reason, run_timeout};

/// Seconds the PowerShell command may take (PowerShell starts slowly on a cold machine).
const PS_SECS: u64 = 8;
/// Prints total and free physical memory in KiB on one line, separated by a comma.
const MEMORY_SCRIPT: &str = "(Get-CimInstance Win32_OperatingSystem | ForEach-Object { $_.TotalVisibleMemorySize, $_.FreePhysicalMemory }) -join ','";

/// The processor (not read on Windows, so unknown), total memory, free memory (bytes) and the
/// NVIDIA cards on Windows. Notes say which probe failed.
pub fn windows_hardware(
    notes: &mut Vec<String>,
) -> (CpuInfo, Option<u64>, Option<u64>, Vec<GpuInfo>) {
    let (total, free) = windows_memory(notes);
    let gpus = nvidia_gpus(notes);
    notes.push(
        "Graphics: AMD and Intel video memory is not read on Windows, so those cards stay unknown."
            .to_owned(),
    );
    (CpuInfo::default(), total, free, gpus)
}

/// Total and free memory from PowerShell. A failed command or a missing figure adds a note.
fn windows_memory(notes: &mut Vec<String>) -> (Option<u64>, Option<u64>) {
    let args = ["-NoProfile", "-NonInteractive", "-Command", MEMORY_SCRIPT];
    match run_timeout("powershell", &args, PS_SECS) {
        Ok(text) => {
            let (total, free) = parse_windows_memory(&text);
            if total.is_none() || free.is_none() {
                notes.push("Memory: PowerShell ran but gave no memory figures.".to_owned());
            }
            (total, free)
        }
        Err(e) => {
            notes.push(format!(
                "Memory: the PowerShell query did not run ({}).",
                run_reason(e)
            ));
            (None, None)
        }
    }
}
