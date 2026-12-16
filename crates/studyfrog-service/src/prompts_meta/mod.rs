//! Prompt categories and parameters (STORY-0092): how the library groups the standard prompts, and
//! the choices (such as the depth of an explanation) that are put into a prompt's text.

mod category;
mod fill;
mod params;

pub use self::category::{CATEGORIES, PromptCategory, category_name, category_of};
pub use self::fill::fill_params;
pub use self::params::{LANGUAGE_PARAM, PromptParam, params_of};
