#[macro_use]
mod macros;
use std::io::{IsTerminal, Write as _, stdin, stdout};

use crossterm::terminal;
mod box_case;
mod color;
mod get_input;
mod get_multiple_input;
mod menu;
mod theme;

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

/// Provides all possible actions from an interactive operation.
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
/// Disables raw mode when drop
#[must_use]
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

/// Executes a custom cleanup action when dropped.
#[must_use]
pub struct Guard<F: FnOnce()> {
    drop_action: Option<F>,
}
impl<F: FnOnce()> Guard<F> {
    pub fn new(drop_action: F) -> Self {
        Guard {
            drop_action: Some(drop_action),
        }
    }
}
impl<F: FnOnce()> Drop for Guard<F> {
    fn drop(&mut self) {
        if let Some(action) = self.drop_action.take() {
            action()
        }
    }
}

/// Checks whether the current environment is an interactive terminal.
fn check_environment() {
    assert!(
        stdout().is_terminal() && stdin().is_terminal(),
        "tamettui requires an interactive terminal environment.",
    );
}

fn print_flush(text: &str) {
    let mut out = stdout().lock();
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}
