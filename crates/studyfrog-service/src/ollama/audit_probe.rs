//! The hardware audit's probes: read the system's files and run its read-only commands, then hand
//! the text to the parsers. A probe that fails leaves its values unknown and adds a note saying why.

use std::fs;
use std::path::{Path, PathBuf};

use super::audit_gpu::nvidia_gpus;
use super::audit_macos::mac_hardware;
use super::audit_parse::{parse_cpuinfo, parse_df_available, parse_meminfo};
use super::audit_sysfs::sysfs_gpus;
use super::audit_types::{Audit, CpuInfo, GpuInfo, Os};
use super::audit_windows::windows_hardware;
use super::run::run_timeout;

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
