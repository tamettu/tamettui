use crossterm::terminal::{self, enable_raw_mode, is_raw_mode_enabled};
use std::io::{IsTerminal, Read, Write as _, stdin, stdout};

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
    /// # Panics
    /// * Panics when value is [`EnterResult::Quit`]
    /// * Panics [`EnterResult::InvalidEnter`]
    pub fn unwrap(self) -> T {
        match self {
            EnterResult::OkEnter(val) => val,
            EnterResult::Quit => panic!("called `EnterResult::unwrap()` on a `Quit` value"),
            EnterResult::InvalidEnter(msg) => {
                panic!("called `EnterResult::unwrap()` on a `InvalidEnter` value: {msg}")
            }
        }
    }
    pub fn unwrap_or(self, default: T) -> T {
        match self {
            EnterResult::OkEnter(val) => val,
            _ => default,
        }
    }
    pub fn is_ok(&self) -> bool {
        matches!(self, EnterResult::OkEnter(_))
    }
    pub fn is_quit(&self) -> bool {
        matches!(self, EnterResult::Quit)
    }
    pub fn is_invalid(&self) -> bool {
        matches!(self, EnterResult::InvalidEnter(_))
    }
    pub fn ok(self) -> Option<T> {
        match self {
            EnterResult::OkEnter(a) => Some(a),
            _ => None,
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
pub fn check_environment() {
    assert!(
        stdout().is_terminal() && stdin().is_terminal(),
        "tamettui requires an interactive terminal environment.",
    );
}

pub fn print_flush(text: &str) {
    let mut out = stdout().lock();
    let _ = out.write_all(text.as_bytes());
    let _ = out.flush();
}

pub fn is_dec_1049h() -> bool {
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
