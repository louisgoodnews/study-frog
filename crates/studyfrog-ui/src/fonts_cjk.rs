//! Runtime loader for OS system CJK fonts (DEC-0084 option 3, DEC-0109).
//!
//! Probes platform font paths in priority order, reads present files safely without bundling
//! multi-megabyte CJK fonts into the binary, and skips missing fonts without error.

use std::collections::HashSet;

use eframe::egui::FontData;

/// Windows system CJK fonts under `C:\Windows\Fonts\`, in priority order per script.
const WINDOWS_FONTS: &[(&str, &[&str])] = &[
    (
        "cjk-zh-hans",
        &[r"C:\Windows\Fonts\msyh.ttc", r"C:\Windows\Fonts\simsun.ttc"],
    ),
    (
        "cjk-zh-hant",
        &[
            r"C:\Windows\Fonts\msjh.ttc",
            r"C:\Windows\Fonts\mingliub.ttc",
        ],
    ),
    (
        "cjk-ja",
        &[
            r"C:\Windows\Fonts\YuGothR.ttc",
            r"C:\Windows\Fonts\meiryo.ttc",
            r"C:\Windows\Fonts\msgothic.ttc",
        ],
    ),
    (
        "cjk-ko",
        &[
            r"C:\Windows\Fonts\malgun.ttf",
            r"C:\Windows\Fonts\gulim.ttc",
        ],
    ),
];

/// macOS system CJK fonts under `/System/Library/Fonts/` and `/Library/Fonts/`.
const MACOS_FONTS: &[(&str, &[&str])] = &[
    (
        "cjk-zh",
        &[
            "/System/Library/Fonts/PingFang.ttc",
            "/System/Library/Fonts/Supplemental/PingFang.ttc",
            "/System/Library/Fonts/Hiragino Sans GB.ttc",
            "/Library/Fonts/Hiragino Sans GB.ttc",
        ],
    ),
    (
        "cjk-ja",
        &[
            "/System/Library/Fonts/ヒラギノ角ゴシック W3.ttc",
            "/System/Library/Fonts/Hiragino Sans GB.ttc",
            "/Library/Fonts/Hiragino Sans GB.ttc",
            "/Library/Fonts/Osaka.ttf",
        ],
    ),
    (
        "cjk-ko",
        &[
            "/System/Library/Fonts/AppleSDGothicNeo.ttc",
            "/Library/Fonts/AppleSDGothicNeo.ttc",
        ],
    ),
];

/// Linux pan-CJK Noto Sans paths under `/usr/share/fonts/`.
const LINUX_PAN_CJK: &[&str] = &[
    "/usr/share/fonts/opentype/noto/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/noto-cjk/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/google-noto-cjk/NotoSansCJK-Regular.ttc",
    "/usr/share/fonts/truetype/noto/NotoSansCJK-Regular.ttc",
];

/// Linux per-script CJK fallback fonts when no pan-CJK `.ttc` is installed.
const LINUX_FONTS: &[(&str, &[&str])] = &[
    (
        "cjk-zh-hans",
        &[
            "/usr/share/fonts/opentype/noto/NotoSansSC-Regular.otf",
            "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
            "/usr/share/fonts/wenquanyi/wqy-zenhei/wqy-zenhei.ttc",
        ],
    ),
    (
        "cjk-zh-hant",
        &[
            "/usr/share/fonts/opentype/noto/NotoSansTC-Regular.otf",
            "/usr/share/fonts/truetype/wqy/wqy-zenhei.ttc",
        ],
    ),
    (
        "cjk-ja",
        &["/usr/share/fonts/opentype/noto/NotoSansJP-Regular.otf"],
    ),
    (
        "cjk-ko",
        &["/usr/share/fonts/opentype/noto/NotoSansKR-Regular.otf"],
    ),
];

/// Probes OS CJK font paths and loads the first readable font per script as `FontData::from_owned`.
///
/// Missing or unreadable files are ignored gracefully; identical paths (such as a shared `.ttc`)
/// are loaded only once.
pub(super) fn load_system_fonts() -> Vec<(String, FontData)> {
    if cfg!(target_os = "windows") {
        return load_groups(WINDOWS_FONTS);
    }
    if cfg!(target_os = "macos") {
        return load_groups(MACOS_FONTS);
    }
    for &path in LINUX_PAN_CJK {
        if let Ok(bytes) = std::fs::read(path) {
            return vec![("cjk-pan".to_owned(), FontData::from_owned(bytes))];
        }
    }
    load_groups(LINUX_FONTS)
}

/// Reads the first existing font file from each `(name, paths)` group, deduplicating paths.
fn load_groups(groups: &[(&str, &[&str])]) -> Vec<(String, FontData)> {
    let mut seen_paths: HashSet<&str> = HashSet::new();
    let mut loaded = Vec::new();
    for &(name, paths) in groups {
        for &path in paths {
            if seen_paths.contains(path) {
                break;
            }
            if let Ok(bytes) = std::fs::read(path) {
                seen_paths.insert(path);
                loaded.push((name.to_owned(), FontData::from_owned(bytes)));
                break;
            }
        }
    }
    loaded
}

/// True when a BCP-47 / locale tag selects Simplified/Traditional Chinese, Japanese, or Korean.
pub(super) fn is_cjk_tag(tag: &str) -> bool {
    tag.split(['-', '_'])
        .next()
        .is_some_and(|lang| matches!(lang.to_ascii_lowercase().as_str(), "zh" | "ja" | "ko"))
}
