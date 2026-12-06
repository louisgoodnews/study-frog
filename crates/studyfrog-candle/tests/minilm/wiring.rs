//! The installed model is picked up by the runtime loader, with no fallback reason.

use super::support::model_dir;

#[test]
fn the_installed_model_is_picked_up_without_a_fallback_reason() {
    let dir = model_dir();
    let Some(models) = dir.parent() else { return };
    if !dir.join("model.safetensors").exists() {
        println!("SKIPPED: no model in {}", dir.display());
        return;
    }
    let (runtime, why) =
        studyfrog_slm::models::open_runtime(Some(models), Some(studyfrog_candle::minilm_loader));
    assert_eq!(why, None);
    assert!(runtime.name().contains("MiniLM"), "{}", runtime.name());
}
