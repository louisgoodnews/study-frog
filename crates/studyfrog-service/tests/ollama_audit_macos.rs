#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! TASK-0334: macOS hardware survey parsers, probe failure notes, and fit rules on recorded output.

use studyfrog_service::ollama::audit_mac_parse::{parse_mac_displays, parse_vram_size};
use studyfrog_service::ollama::audit_parse::{mac_x86_flags, parse_number, parse_vm_stat_free};
use studyfrog_service::ollama::audit_probe::{Inputs, read_audit};
use studyfrog_service::ollama::audit_types::{Audit, CpuInfo, Os};
use studyfrog_service::ollama::catalog::CatalogModel;
use studyfrog_service::ollama::fit::{Fit, rank, vram_free_of};

const GIB: u64 = 1024 * 1024 * 1024;
const APPLE_SILICON_JSON: &str = r#"{
  "SPDisplaysDataType": [
    {
      "_name": "Apple M2 Pro",
      "sppci_model": "Apple M2 Pro",
      "sppci_cores": "19",
      "sppci_device_type": "spdisplays_gpu",
      "spdisplays_vendor": "sppci_vendor_Apple"
    }
  ]
}"#;
const INTEL_MAC_JSON: &str = r#"{
  "SPDisplaysDataType": [
    {
      "_name": "AMD Radeon Pro 5500M",
      "sppci_model": "AMD Radeon Pro 5500M",
      "spdisplays_vram": "4 GB",
      "sppci_device_type": "spdisplays_gpu"
    },
    {
      "_name": "Intel UHD Graphics 630",
      "sppci_model": "Intel UHD Graphics 630",
      "spdisplays_vram_shared": "1536 MB",
      "sppci_device_type": "spdisplays_gpu"
    }
  ]
}"#;
const VM_STAT_16K: &str = "Mach Virtual Memory Statistics: (page size of 16384 bytes)\nPages free:                              786432.\n";
const VM_STAT_4K: &str = "Mach Virtual Memory Statistics: (page size of 4096 bytes)\nPages free:                              2097152.\n";

fn model(name: &str, need: u64) -> CatalogModel {
    CatalogModel {
        name: name.to_owned(),
        parameters: "7B".to_owned(),
        parameters_millions: 7000,
        quantization: "Q4_K_M".to_owned(),
        download_bytes: Some(need / 2),
        memory_bytes: Some(need),
    }
}

#[test]
fn apple_silicon_reports_gpu_model_cores_and_shared_unified_memory() {
    let gpus = parse_mac_displays(APPLE_SILICON_JSON, true);
    assert_eq!(gpus.len(), 1);
    assert_eq!(gpus[0].name, "Apple M2 Pro (19 cores)");
    assert!(gpus[0].shared);
    assert_eq!(gpus[0].vram_total, None);
    assert_eq!(vram_free_of(&gpus), None);

    let audit = Audit {
        os: Os::MacOs,
        cpu: CpuInfo {
            model: Some("Apple M2 Pro".to_owned()),
            logical_cores: parse_number("12\n").and_then(|n| u32::try_from(n).ok()),
            neon: Some(true),
            ..CpuInfo::default()
        },
        ram_total: parse_number("34359738368\n"),
        ram_free: parse_vm_stat_free(VM_STAT_16K),
        gpus,
        ..Audit::default()
    };
    let suggestions = rank(
        &[model("qwen:7b", 5 * GIB), model("huge:70b", 40 * GIB)],
        &audit,
        &[],
    );
    assert_eq!(suggestions[0].name, "qwen:7b");
    assert_eq!(suggestions[0].fit, Fit::Memory);
    assert_eq!(suggestions[1].fit, Fit::TooLarge);
}

#[test]
fn intel_mac_reports_discrete_amd_and_shared_intel_gpus() {
    let gpus = parse_mac_displays(INTEL_MAC_JSON, false);
    assert_eq!(gpus.len(), 2);
    assert_eq!(gpus[0].name, "AMD Radeon Pro 5500M");
    assert!(!gpus[0].shared);
    assert_eq!(gpus[0].vram_total, Some(4 * GIB));
    assert_eq!(gpus[1].name, "Intel UHD Graphics 630");
    assert!(gpus[1].shared);
    assert_eq!(gpus[1].vram_total, None);

    let cpu = mac_x86_flags("FPU AVX1.0 FMA F16C", "AVX2");
    let audit = Audit {
        os: Os::MacOs,
        cpu,
        ram_total: Some(16 * GIB),
        ram_free: parse_vm_stat_free(VM_STAT_4K),
        gpus,
        ..Audit::default()
    };
    let suggestions = rank(&[model("small:3b", 3 * GIB)], &audit, &[]);
    assert_eq!(suggestions[0].fit, Fit::Memory);
    assert_eq!(parse_vram_size("1536 MB"), Some(1536 * 1024 * 1024));
}

#[test]
fn failed_macos_probes_name_each_failed_probe() {
    if cfg!(target_os = "macos") {
        return;
    }
    let audit = read_audit(&Inputs {
        os: Os::MacOs,
        models_dir: None,
    });
    assert!(audit.notes.iter().any(|n| n.contains("sysctl")));
    assert!(audit.notes.iter().any(|n| n.contains("vm_stat")));
    assert!(audit.notes.iter().any(|n| n.contains("system_profiler")));
}
