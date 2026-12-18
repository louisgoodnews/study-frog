use super::*;

/// The result of storing `app.toml`: a failure is reported, success changes nothing.
pub fn saved(state: &mut State, result: Result<(), String>) -> Vec<Effect> {
    if let Err(e) = result {
        state.notice = Some(Notice {
            kind: NoticeKind::Error,
            text: format!("Could not remember the vault: {e}"),
        });
    }
    Vec::new()
}

/// Messages of the vault's scheduling switches.
#[derive(Debug, Clone, PartialEq)]
pub enum SrsMsg {
    /// The calibrated starting difficulty was switched on or off.
    CalibratedStart(bool),
    /// The switch was written: the refreshed vault, or why it could not be.
    CalibratedStartApplied(Result<Box<crate::state::VaultInfo>, String>),
}

/// Ask for the switch to be written, and keep the refreshed vault (or say why it failed).
pub fn srs(state: &mut State, msg: SrsMsg) -> Vec<Effect> {
    match msg {
        SrsMsg::CalibratedStart(on) => vec![Effect::Vault(EffectVault::SetCalibratedStart(on))],
        SrsMsg::CalibratedStartApplied(Ok(info)) => {
            state.vault = Some(*info);
            state.notice = Some(Notice {
                kind: NoticeKind::Info,
                text: "The starting difficulty setting was saved; new cards use it from their first answer."
                    .to_owned(),
            });
            Vec::new()
        }
        SrsMsg::CalibratedStartApplied(Err(e)) => {
            state.notice = Some(Notice {
                kind: NoticeKind::Error,
                text: format!("Could not save the starting difficulty setting: {e}"),
            });
            Vec::new()
        }
    }
}
