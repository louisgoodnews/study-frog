//! The sherpa-onnx runtime plan (STORY-0325, ADR 0016, DEC-0041): the release asset's size and SHA-256, the URL it is
//! fetched from, the folder it unpacks into, and where it is offered.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use studyfrog_net::speech_plan::speech_offers;
use studyfrog_net::speech_runtime_plan::sherpa_runtime_plan;

#[test]
fn runtime_plan_matches_the_release_asset_record() {
    let offer = sherpa_runtime_plan();
    assert_eq!(offer.folder, "speech/sherpa-onnx");
    assert!(
        offer.archive,
        "the runtime is one archive, unpacked after the check"
    );
    assert!(offer.licence.contains("Apache-2.0"), "{}", offer.licence);
    assert_eq!(offer.plan.source_host, "github.com");
    let [file] = offer.plan.files.as_slice() else {
        panic!("one archive expected, got {:?}", offer.plan.files);
    };
    // The pinned asset of each platform, from the release record for tag v2.0.3.
    let (name, bytes, sha) = if cfg!(windows) {
        (
            "sherpa-onnx-v2.0.3-win-x64-shared-MD-Release.tar.bz2",
            27_162_680,
            "dd1eea0b1f88733aefebd8397412b7f17d00fa1d44140f4c69d11f060c0156d5",
        )
    } else {
        (
            "sherpa-onnx-v2.0.3-linux-x64-shared.tar.bz2",
            29_936_514,
            "615b1bf0140bf09051c15fde6579e48543696352ebd477217d2e69b49d9aec13",
        )
    };
    assert_eq!(file.name, name);
    assert_eq!(
        file.url,
        format!("https://github.com/k2-fsa/sherpa-onnx/releases/download/v2.0.3/{name}")
    );
    assert_eq!(file.expected_bytes, bytes);
    assert_eq!(file.sha256, sha);
    assert_eq!(file.sha256.len(), 64);
}

#[test]
fn runtime_is_offered_last_on_windows_and_linux_only() {
    let offers = speech_offers();
    if cfg!(any(windows, target_os = "linux")) {
        assert_eq!(offers.len(), 4);
        assert_eq!(offers[3], sherpa_runtime_plan());
    } else {
        assert_eq!(offers.len(), 3);
        assert!(offers.iter().all(|o| !o.archive));
    }
    assert!(offers[..3].iter().all(|o| !o.archive));
}
