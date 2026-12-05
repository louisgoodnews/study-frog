//! The NVIDIA probe: the names and video memory of the cards `nvidia-smi` lists. It runs on Linux
//! and on Windows, where the driver ships the same tool.

use super::audit_parse::parse_nvidia_smi;
use super::audit_types::GpuInfo;
use super::run::{run_reason, run_timeout};

/// Seconds the `nvidia-smi` command may take.
const SMI_SECS: u64 = 3;

/// The NVIDIA cards and their video memory. A probe that fails, or lists no card, adds a note
/// saying why; the cards are then empty.
pub fn nvidia_gpus(notes: &mut Vec<String>) -> Vec<GpuInfo> {
    let args = [
        "--query-gpu=name,memory.total,memory.free",
        "--format=csv,noheader,nounits",
    ];
    match run_timeout("nvidia-smi", &args, SMI_SECS) {
        Ok(text) => {
            let gpus = parse_nvidia_smi(&text);
            if gpus.is_empty() {
                notes.push("NVIDIA video memory: nvidia-smi listed no cards.".to_owned());
            }
            gpus
        }
        Err(e) => {
            notes.push(format!(
                "NVIDIA video memory: nvidia-smi did not run ({}).",
                run_reason(e)
            ));
            Vec::new()
        }
    }
}
