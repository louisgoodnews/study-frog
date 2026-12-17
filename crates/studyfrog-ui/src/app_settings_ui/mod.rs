//! The tabs of the settings screen and the remembered tab, kept in `app.toml` (one file per profile). Pure.

use crate::effect::EffectVault;
use studyfrog_core::settings::AppSettings;
use crate::effect::Effect;
use crate::state::{Notice, NoticeKind, State};

mod settingstab;
mod saved;

pub use settingstab::*;
pub use saved::*;
