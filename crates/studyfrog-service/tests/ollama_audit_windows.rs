//! The Windows memory and NVIDIA parsers on recorded command output, the notes an unsupported system
//! gets, and the wording of a failed probe. No test needs a real graphics card or PowerShell.

use studyfrog_service::ollama::audit_parse::{parse_nvidia_smi, parse_windows_memory};
use studyfrog_service::ollama::audit_probe::{Inputs, read_audit};
use studyfrog_service::ollama::audit_types::Os;
use studyfrog_service::ollama::run::{RunError, run_reason};

const KIB: u64 = 1024;
const MIB: u64 = 1024 * 1024;

#[test]
fn windows_memory_reads_total_and_free_in_bytes() {
    // Recorded PowerShell output: 16 GiB total and 6 GiB free, in KiB, with a Windows line ending.
    let (total, free) = parse_windows_memory("16777216,6291456\r\n");
    assert_eq!(total, Some(16_777_216 * KIB));
    assert_eq!(free, Some(6_291_456 * KIB));
}

#[test]
fn windows_memory_skips_blank_lines_around_the_figures() {
    let (total, free) = parse_windows_memory("\n\n16777216,6291456\n\n");
    assert_eq!(total, Some(16_777_216 * KIB));
    assert_eq!(free, Some(6_291_456 * KIB));
}

#[test]
fn windows_memory_gives_nothing_for_empty_or_bad_output() {
    assert_eq!(parse_windows_memory(""), (None, None));
    assert_eq!(parse_windows_memory("\r\n"), (None, None));
    assert_eq!(
        parse_windows_memory("Get-CimInstance : Access denied"),
        (None, None)
    );
}

#[test]
fn windows_memory_keeps_the_figure_it_has() {
    let (total, free) = parse_windows_memory("16777216\n");
    assert_eq!(total, Some(16_777_216 * KIB));
    assert_eq!(free, None);
}

#[test]
fn nvidia_smi_on_windows_reads_name_and_video_memory_in_mib() {
    // Recorded `nvidia-smi --query-gpu=... --format=csv,noheader,nounits` output on Windows.
    let gpus = parse_nvidia_smi("NVIDIA GeForce RTX 3060, 12288, 9000\r\n");
    assert_eq!(gpus.len(), 1);
    assert_eq!(gpus[0].name, "NVIDIA GeForce RTX 3060");
    assert_eq!(gpus[0].vram_total, Some(12_288 * MIB));
    assert_eq!(gpus[0].vram_free, Some(9_000 * MIB));
    assert!(!gpus[0].shared);
}

#[test]
fn nvidia_smi_with_no_cards_lists_none() {
    assert!(parse_nvidia_smi("").is_empty());
    assert!(parse_nvidia_smi("\r\n").is_empty());
}

#[test]
fn a_failed_probe_says_why() {
    assert_eq!(run_reason(RunError::NotFound), "the program was not found");
    assert_eq!(
        run_reason(RunError::Failed),
        "it failed or did not finish in time"
    );
}

#[test]
fn a_system_without_probes_says_nothing_was_read() {
    let audit = read_audit(&Inputs {
        os: Os::Other,
        models_dir: None,
    });
    assert_eq!(audit.ram_free, None);
    assert_eq!(audit.notes.len(), 1);
    assert!(audit.notes[0].contains("no probes"));
}
