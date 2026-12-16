//! The Appearance tab of the settings: theme, size, density, colours, motion, start-up and the window. Every change is
//! stored, saved and shown at once; the sample at the end shows what the choices make of the interface.

mod sections;
pub(super) use self::sections::{defaults_section, language_section, sample_section};
use eframe::egui::{self, Color32, RichText, Role, Sense, Stroke, WidgetInfo, vec2};
use studyfrog_core::appearance::{
    ACCENT_LIST, Accent, Density, StartScreen, TEXT_SIZES, ThemeChoice, ZOOMS, accent_name,
};

use crate::appearance_ui::AppearanceMsg;
use crate::msg::Msg;
use crate::state::State;
use crate::theme::{Look, palette_of, palette_with};
use crate::view::{home_hero, kit};

mod colours;
mod common;
mod size;
mod startup;
mod theme;

pub(super) use self::colours::colours_section;
pub(super) use self::common::choice;
use self::common::{group, send};
pub(super) use self::size::size_section;
pub(super) use self::startup::startup_section;
pub(super) use self::theme::{theme_choice, theme_section};
