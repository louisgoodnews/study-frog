//! The hardware audit's probes: read the system's files and run its read-only commands, then hand
//! the text to the parsers. A probe that fails leaves its values unknown and adds a note saying why.

use std::fs;
use std::path::{Path, PathBuf};

use super::audit_gpu::nvidia_gpus;
use super::audit_parse::{
    mac_x86_flags, parse_cpuinfo, parse_df_available, parse_meminfo, parse_number,
    parse_vm_stat_free,
};
use super::audit_sysfs::sysfs_gpus;
use super::audit_types::{Audit, CpuInfo, GpuInfo, Os};
use super::audit_windows::windows_hardware;
use super::run::{run_reason, run_timeout};

/// Seconds a probe command may take.
const PROBE_SECS: u64 = 3;

/// The operating system this build runs on.
pub fn current_os() -> Os {
    if cfg!(target_os = "linux") {
        Os::Linux
    } else if cfg!(target_os = "macos") {
        Os::MacOs
    } else if cfg!(target_os = "windows") {
        Os::Windows
    } else {
        Os::Other
    }
}

/// What the audit needs from the caller: the system and the folder where models are stored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inputs {
    /// The operating system.
    pub os: Os,
    /// The folder the models are stored in (its free space is reported), if known.
    pub models_dir: Option<PathBuf>,
}

/// Run the whole audit.
pub fn read_audit(inputs: &Inputs) -> Audit {
    let mut notes = Vec::new();
    let (cpu, ram_total, ram_free, gpus) = match inputs.os {
        Os::Linux => linux_hardware(&mut notes),
        Os::MacOs => mac_hardware(&mut notes),
        Os::Windows => windows_hardware(&mut notes),
        Os::Other => {
            notes.push("Hardware: this system has no probes, so nothing was read.".to_owned());
            (CpuInfo::default(), None, None, Vec::new())
        }
    };
    let disk_free = inputs
        .models_dir
        .as_deref()
        .and_then(nearest_existing)
        .and_then(|p| disk_free_at(&p));
    if inputs.models_dir.is_some() && disk_free.is_none() {
        notes.push("Disk: the free space of the models folder could not be read.".to_owned());
    }
    Audit {
        os: inputs.os,
        cpu,
        ram_total,
        ram_free,
        gpus,
        models_dir: inputs.models_dir.as_ref().map(|p| p.display().to_string()),
        disk_free,
        notes,
    }
}

/// The processor, total and free memory (bytes), and the graphics cards one platform's probes read.
type Hardware = (CpuInfo, Option<u64>, Option<u64>, Vec<GpuInfo>);

/// Linux: `/proc` for the processor and memory, `nvidia-smi` and sysfs for the graphics cards.
fn linux_hardware(notes: &mut Vec<String>) -> Hardware {
    let cpu = fs::read_to_string("/proc/cpuinfo")
        .map(|t| parse_cpuinfo(&t))
        .unwrap_or_default();
    let (total, free) = match fs::read_to_string("/proc/meminfo") {
        Ok(t) => parse_meminfo(&t),
        Err(_) => {
            notes.push("Memory: /proc/meminfo could not be read.".to_owned());
            (None, None)
        }
    };
    let mut gpus = nvidia_gpus(notes);
    gpus.extend(sysfs_gpus());
    (cpu, total, free, gpus)
}

/// macOS: `sysctl` for the processor and total memory, `vm_stat` for free memory, and the Apple GPU.
fn mac_hardware(notes: &mut Vec<String>) -> Hardware {
    let text = |args: &[&str]| run_timeout("sysctl", args, PROBE_SECS).ok();
    let number = |key: &str| text(&["-n", key]).and_then(|t| parse_number(&t));
    let arm = number("hw.optional.arm64") == Some(1);
    let features = text(&["-n", "machdep.cpu.features"]).unwrap_or_default();
    let leaf7 = text(&["-n", "machdep.cpu.leaf7_features"]).unwrap_or_default();
    let mut cpu = mac_x86_flags(&features, &leaf7);
    cpu.model = text(&["-n", "machdep.cpu.brand_string"]).map(|t| t.trim().to_owned());
    cpu.logical_cores = number("hw.ncpu").and_then(|n| u32::try_from(n).ok());
    cpu.neon = arm.then_some(true);
    let total = number("hw.memsize");
    if total.is_none() {
        notes.push("Memory: sysctl gave no total memory.".to_owned());
    }
    let free = match run_timeout("vm_stat", &[], PROBE_SECS) {
        Ok(t) => parse_vm_stat_free(&t),
        Err(e) => {
            notes.push(format!("Memory: vm_stat did not run ({}).", run_reason(e)));
            None
        }
    };
    let gpus = if arm {
        vec![GpuInfo {
            name: "Apple GPU".to_owned(),
            vram_total: None,
            vram_free: None,
            shared: true,
        }]
    } else {
        Vec::new()
    };
    (cpu, total, free, gpus)
}

/// The folder itself, or the nearest parent that exists (a models folder may not exist yet).
pub fn nearest_existing(path: &Path) -> Option<PathBuf> {
    path.ancestors().find(|p| p.exists()).map(Path::to_path_buf)
}

/// The free bytes on the disk that holds `path`, from `df -Pk`.
fn disk_free_at(path: &Path) -> Option<u64> {
    let arg = path.to_string_lossy().into_owned();
    run_timeout("df", &["-Pk", &arg], PROBE_SECS)
        .ok()
        .and_then(|t| parse_df_available(&t))
}
