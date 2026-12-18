//! `--screenshot FILE [--screen NAME] [--size WxH]`: open the window, go to a screen, save a picture of it as a
//! PNG and exit. For looking at the real rendering without a person at the keyboard.
pub mod canvas;
pub mod exam;
mod frame;
mod go;
pub mod pdf;
pub mod recall;
mod screen;
mod shot;
pub mod stack_menu;
mod window;

pub(crate) use frame::save;
pub(crate) use frame::step;
pub use shot::{Shot, theme_arg};
