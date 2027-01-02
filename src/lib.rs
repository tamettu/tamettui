#![doc = include_str!("../README.md")]
#[macro_use]
mod macros;
mod box_case;
mod color;
mod get_input;
mod get_multiple_input;
mod menu;
mod theme;
mod utils;

pub use box_case::BoxCaseOutfit;
pub use color::Color;
pub use crossterm::event::KeyCode;
pub use get_input::{
    TextBarOutfit, get_input, get_input_text_bar, get_key, get_one_input_text_bar,
};
pub use get_multiple_input::{
    Picture, QuestionDetail, QuestionDetailShortLive, get_multiple_input,
    get_multiple_input_fixed_size, get_multiple_input_picture,
    get_multiple_input_picture_fixed_size,
};
pub use menu::{
    MenuOutfit, menu, menu_with_custom_search, menu_with_search, multi_select,
    multi_select_with_custom_search, multi_select_with_search,
};
#[doc(hidden)]
pub use utils::EnterResult::*;
pub use utils::{EnterResult, Guard, RawGuard};
use utils::{check_environment, print_flush};
