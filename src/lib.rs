#[macro_use]
mod macros;

use crossterm::terminal::{self, enable_raw_mode, is_raw_mode_enabled};
use std::io::{IsTerminal, Read, Write as _, stdin, stdout};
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

fn is_dec_1049h() -> bool {
    let _rg = if !is_raw_mode_enabled().unwrap_or(false) {
        let _ = enable_raw_mode();
        Some(RawGuard::new())
    } else {
        None
    };
    let mut s_out = stdout();
    let mut s_in = stdin();
    let _ = s_out.write_all(b"\x1b[?1049$p\x1b[c");
    let _ = stdout().flush();
    let mut response: Vec<u8> = Vec::with_capacity(128);
    let mut buf = [0u8; 1];
    while s_in.read(&mut buf).is_ok_and(|u| u > 0) {
        response.push(buf[0]);
        if response.ends_with(b"c") {
            break;
        }
        if response.len() > 128 {
            return false;
        }
    }
    response.windows(3).any(|w| w == b"1$y")
}
