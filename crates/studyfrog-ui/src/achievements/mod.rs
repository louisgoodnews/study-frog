//! The achievements screen's update logic. Pure.

use crate::effect::{Effect, EffectReports, EffectVault};
use studyfrog_achieve::companion::cosmetic_for_rule;
use studyfrog_core::achievement::Metric;
use studyfrog_core::settings::AppSettings;
use studyfrog_service::achievements::{AchievementReport, Entry};
use crate::state::{Notice, NoticeKind, State};

mod unlockreveal;
mod category;

pub use unlockreveal::*;
pub use category::*;
