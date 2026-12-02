//! BUG-0063, DEC-0011: the first touch is stored in the app settings, so later launches start in the
//! touch layout. The viewer rule is tested in `tests/pdf_touch_targets.rs`; this checks the stored result.
use studyfrog_ui::effect::{Effect, EffectVault};
use studyfrog_ui::msg::{Msg, MsgVault};
use studyfrog_ui::state::State;
use studyfrog_ui::update::update;

#[test]
fn a_first_touch_is_stored_so_later_launches_start_in_the_touch_layout() {
    let (s, fx) = update(State::default(), Msg::Vault(MsgVault::TouchSeen));
    assert!(s.app.touch_seen);
    assert!(matches!(
        &fx[..],
        [Effect::Vault(EffectVault::SaveAppSettings(a))] if a.touch_seen
    ));
}
