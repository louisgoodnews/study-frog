//! The appearance and start-up settings in the state: changing them (saved at once, shown at once by
//! [`crate::theme_apply::sync`]), the start screen, the last screen and the window. Pure.

use crate::effect::EffectVault;
use studyfrog_core::appearance::{
    Accent, Appearance, Density, StartScreen, TEXT_SIZES, ThemeChoice, WindowState, ZOOMS,
    appearance_default, step_of,
};
use crate::effect::Effect;
use crate::state::{Screen, State};

mod appearancemsg;
mod changed;

pub use appearancemsg::*;
pub use changed::*;
