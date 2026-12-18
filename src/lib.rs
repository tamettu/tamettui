macro_rules! chain_creator {
    ($($value_name:ident: $type:ty),+$(,)?) => {
        $(
            pub fn $value_name(mut self, $value_name: $type) -> Self{
            self.$value_name = $value_name;
            self
            }
        )*
    };
}
#[macro_export]
macro_rules! inputs {
    ($quit_key:expr, $($item:ident),+$(,)?) => {{
        let mut items = [$(&mut $item),+];
        $crate::get_multiple_input::get_multiple_input($quit_key, &mut items)
    }};
}
#[macro_export]
macro_rules! inputspic {
    ($quit_key:expr, $picture:expr, $($item:ident),+$(,)?) =>{{
        let mut items = [$(&mut $item),+];
        $crate::get_multiple_input::get_multiple_input_picture($quit_key, $picture, &mut items)

    }};
}
#[macro_export]
macro_rules! inputs_resize {
    ($quit_key:expr, $h:expr, $c:expr, $menu_outfit:expr, $($item:ident),+$(,)?) => {{
        let mut items = [$(&mut $item),+];
        $crate::get_multiple_input::get_multiple_input_fixed_size($quit_key, &mut items, $h, $c, $menu_outfit)
    }};
}
#[macro_export]
macro_rules! inputspic_resize {
    ($quit_key:expr, $picture:expr, $h:expr, $c:expr, $menu_outfit:expr, $($item:ident),+$(,)?) =>{{
        let mut items = [$(&mut $item),+];
        $crate::get_multiple_input::get_multiple_input_picture_fixed_size($quit_key, $picture, &mut items, $h, $c, $menu_outfit)

    }};
}

pub use crossterm::event::KeyCode;
pub mod box_case;
pub mod color;
pub mod get_input;
pub mod get_multiple_input;
pub mod menu;
pub use box_case::BoxCaseOutfit;
pub use color::Color;
use crossterm::terminal;
pub use get_input::{
    TextBarOutfit, get_input, get_input_text_bar, get_key, get_one_input_text_bar,
};
pub use get_multiple_input::{
    Picture, QuestionDetail, get_multiple_input, get_multiple_input_fixed_size,
    get_multiple_input_picture, get_multiple_input_picture_fixed_size,
};
pub use menu::{MenuOutfit, menu};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum EnterResult<T> {
    OkEnter(T),
    Quit,
    InvalidEnter(String),
}
impl<T> EnterResult<T> {
    pub fn map<U, F>(self, f: F) -> EnterResult<U>
    where
        F: FnOnce(T) -> U,
    {
        match self {
            EnterResult::OkEnter(val) => EnterResult::OkEnter(f(val)),
            EnterResult::Quit => EnterResult::Quit,
            EnterResult::InvalidEnter(msg) => EnterResult::InvalidEnter(msg),
        }
    }
    pub fn and_then<U, F>(self, f: F) -> EnterResult<U>
    where
        F: FnOnce(T) -> EnterResult<U>,
    {
        match self {
            EnterResult::OkEnter(val) => f(val),
            EnterResult::Quit => EnterResult::Quit,
            EnterResult::InvalidEnter(msg) => EnterResult::InvalidEnter(msg),
        }
    }
}
#[derive(Debug, PartialEq, Eq, Hash)]
pub struct RawGuard;
impl RawGuard {
    pub fn new() -> Self {
        RawGuard
    }
}
impl Drop for RawGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}
