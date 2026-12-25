#![allow(clippy::unwrap_used, clippy::expect_used)] // tests may panic on failure
//! The Noto script fonts draw the scripts of the draft languages (DEC-0084): the text is laid out and found in the tree.
//! A missing glyph panics in this harness, so the check also fails on a font that was not installed.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;

/// Sample text in Devanagari (Hindi), Bengali and Thai, from the draft catalogues, and Arabic presentation forms.
const SAMPLES: [&str; 4] = [
    "नमस्ते दुनिया",
    "নমস্কার বিশ্ব",
    "สวัสดีชาวโลก",
    "\u{FEE1}\u{FEFC}\u{FEB3}",
];

/// Sample text in Simplified Chinese, Traditional Chinese, Japanese, and Korean, from the draft catalogues.
const CJK_SAMPLES: [&str; 8] = [
    "简体中文",
    "繁體中文",
    "日本語",
    "한국어",
    "跟随系统语言",
    "跟隨系統語言",
    "システムの言語に従う",
    "시스템 언어를 따릅니다",
];

#[test]
fn the_script_fonts_draw_the_hindi_bengali_and_thai_drafts() {
    let mut h = Harness::new_ui(|ui| {
        studyfrog_ui::fonts::ensure(ui.ctx());
        for text in SAMPLES {
            ui.label(text);
        }
    });
    h.run_steps(3);
    for text in SAMPLES {
        assert!(h.query_by_label(text).is_some(), "{text} is in the tree");
    }
}

#[test]
fn the_cjk_system_fonts_draw_the_chinese_japanese_and_korean_drafts() {
    let mut h = Harness::new_ui(|ui| {
        studyfrog_ui::fonts::ensure_cjk(ui.ctx());
        for text in CJK_SAMPLES {
            ui.label(text);
        }
    });
    h.run_steps(3);
    for text in CJK_SAMPLES {
        assert!(h.query_by_label(text).is_some(), "{text} is in the tree");
    }
}
