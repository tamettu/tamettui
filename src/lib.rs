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
    Picture, QuestionDetail, get_multiple_input, get_multiple_input_fixed_size,
    get_multiple_input_picture, get_multiple_input_picture_fixed_size,
};
pub use menu::{MenuOutfit, menu, multi_select};
pub use utils::{EnterResult, Guard, RawGuard};
use utils::{check_environment, is_dec_1049h, print_flush};
