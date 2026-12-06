//! The sysfs probe for AMD graphics cards on Linux: their video memory from the driver's files under
//! `/sys/class/drm`. Intel cards are not read.

use std::fs;
use std::path::{Path, PathBuf};

use super::audit_parse::parse_number;
use super::audit_types::GpuInfo;

/// PCI vendor id of AMD in sysfs.
const AMD_VENDOR: &str = "0x1002";

/// AMD cards listed under `/sys/class/drm`, with their video memory where the driver reports it.
pub fn sysfs_gpus() -> Vec<GpuInfo> {
    let Ok(entries) = fs::read_dir("/sys/class/drm") else {
        return Vec::new();
    };
    let mut names: Vec<PathBuf> = entries
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.file_name().is_some_and(|n| is_card(&n.to_string_lossy())))
        .collect();
    names.sort();
    names.iter().filter_map(|p| amd_card(p)).collect()
}

/// Whether a `/sys/class/drm` entry is a card (`card0`, `card1`, ...), not a connector.
fn is_card(name: &str) -> bool {
    name.strip_prefix("card")
        .is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit()))
}

/// One card's AMD record, or `None` when the card is not AMD.
fn amd_card(card: &Path) -> Option<GpuInfo> {
    let device = card.join("device");
    let vendor = fs::read_to_string(device.join("vendor")).ok()?;
    if vendor.trim() != AMD_VENDOR {
        return None;
    }
    let total = read_u64(&device.join("mem_info_vram_total"));
    let used = read_u64(&device.join("mem_info_vram_used"));
    let card_name = card.file_name()?.to_string_lossy().into_owned();
    Some(GpuInfo {
        name: format!("AMD GPU ({card_name})"),
        vram_total: total,
        vram_free: total.zip(used).map(|(t, u)| t.saturating_sub(u)),
        shared: false,
    })
}

/// A sysfs file holding one number, or `None` when it cannot be read.
fn read_u64(path: &Path) -> Option<u64> {
    fs::read_to_string(path).ok().and_then(|t| parse_number(&t))
}
