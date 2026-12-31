use std::{
    borrow::Cow,
    ops::{Bound, RangeBounds},
    rc::Rc,
};

use unicode_width::UnicodeWidthStr;

use crate::{
    EnterResult::{self, InvalidEnter, OkEnter},
    QuestionDetail, TextBarOutfit, get_input_text_bar,
    get_multiple_input::{EnterRequire, TypingDetail},
};

// [typing]
impl<'a> QuestionDetail<'a, TypingDetail<'a>> {
    /// Creates Text Input Question
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use tamettui::{QuestionDetail, TextBarOutfit, req};
    ///
    /// let name = QuestionDetail::new_typing("Please Enter your name > ", TextBarOutfit::default())
    ///     .textbar_outfit(TextBarOutfit::default().cursor('󱣻'))
    ///     .with_require_no_empty()
    ///     .with_require_width(..=30)
    ///     .with_require(req!(|s| s != "i hate mushroom", "You Can't Hate MUSHROOM!"));
    /// let id = QuestionDetail::new_typing("How much you love mushroom? > ", TextBarOutfit::default())
    ///     .with_require_digits()
    ///     .with_require_range(1000..=1000); // won't panic even without checking digits first
    /// ```
    pub fn new_typing(hint: &'a str, textbar_outfit: TextBarOutfit<'a>) -> Self {
        let enter_require = TypingDetail {
            textbar_outfit,
            requires: Vec::new(),
        };
        QuestionDetail {
            enter_require,
            hint: Cow::Borrowed(hint),
            curr_input: String::new(),
        }
    }
    /// Changes `textbar_outfit` of the question
    pub fn textbar_outfit(mut self, textbar_outfit: TextBarOutfit<'a>) -> Self {
        self.enter_require.textbar_outfit = textbar_outfit;
        self
    }
    /// Adds custom condition to text input question.
    ///
    /// For more detail, please proceed to [`QuestionDetail::new_typing`]
    pub fn with_require<F>(mut self, require: F) -> Self
    where
        F: Fn(&str) -> Result<(), String> + 'a,
    {
        self.enter_require.requires.push(Rc::new(require));
        self
    }
    /// Adds no empty condition to text input question.
    ///
    /// For more detail, please proceed to [`QuestionDetail::new_typing`]
    pub fn with_require_no_empty_msg(self, err_msg: impl Into<String>) -> Self {
        self.with_require(req!(|s| !s.trim().is_empty(), err_msg.into()))
    }
    /// Same as [`QuestionDetail::with_require_no_empty_msg`], but no custom error message
    pub fn with_require_no_empty(self) -> Self {
        self.with_require_no_empty_msg("Input cannot be empty")
    }
    /// Adds digits only condition to text input question.
    ///
    /// For more detail, please proceed to [`QuestionDetail::new_typing`]
    pub fn with_require_digits_msg(self, err_msg: impl Into<String>) -> Self {
        self.with_require(req!(
            |s| s.chars().all(|s| s.is_ascii_digit()),
            err_msg.into()
        ))
    }
    /// Same as [`QuestionDetail::with_require_digits_msg`], but no custom error message
    pub fn with_require_digits(self) -> Self {
        self.with_require_digits_msg("Input can only be digits")
    }
    /// Adds limited range (numbers) condition to text input question.
    ///
    /// For more detail, please proceed to [`QuestionDetail::new_typing`]
    pub fn with_require_range_msg<R: RangeBounds<usize> + 'a>(
        self,
        range: R,
        err_msg: impl Into<String>,
    ) -> Self {
        self.with_require(req!(
            move |s| s.trim().parse::<usize>().is_ok_and(|i| range.contains(&i)),
            err_msg.into()
        ))
    }
    /// Same as [`QuestionDetail::with_require_range_msg`], but no custom error message
    pub fn with_require_range<R: RangeBounds<usize> + 'a>(self, range: R) -> Self {
        self.with_require(move |s| {
            let Ok(s_num) = s.trim().parse::<usize>() else {
                return Err("Input must be a valid number!".into());
            };
            if range.contains(&s_num) {
                return Ok(());
            }
            let range_min = match range.start_bound() {
                Bound::Included(&n) => n,
                Bound::Excluded(&n) => n + 1,
                _ => 0,
            };
            let range_max = match range.end_bound() {
                Bound::Included(&n) => n,
                Bound::Excluded(&n) => n.saturating_sub(1),
                _ => 0,
            };
            let message = match s_num {
                a if a < range_min => {
                    format!("Input: {a} is smaller than min range {range_min}")
                }
                a if range_max != 0 && a > range_max => {
                    format!("Input: {a} is larger than max range {range_max}")
                }
                _ => format!("Invalid input. Might be the program problem."),
            };
            Err(message)
        })
    }
    /// Adds limited width condition to text input question.
    ///
    /// For more detail, please proceed to [`QuestionDetail::new_typing`]
    pub fn with_require_width_msg<R: RangeBounds<usize> + 'a>(
        self,
        range: R,
        err_msg: impl Into<String>,
    ) -> Self {
        let msg = err_msg.into();
        self.with_require(req!(move |s| range.contains(&s.trim().width()), msg))
    }
    /// Same as [`QuestionDetail::with_require_width_msg`], but no custom error message
    pub fn with_require_width<R: RangeBounds<usize> + 'a>(self, range: R) -> Self {
        self.with_require(move |s| {
            let text_width = s.trim().width();
            if range.contains(&text_width) {
                return Ok(());
            }
            let range_min = match range.start_bound() {
                Bound::Included(&n) => n,
                Bound::Excluded(&n) => n + 1,
                Bound::Unbounded => 0,
            };
            let range_max = match range.end_bound() {
                Bound::Included(&n) => Some(n),
                Bound::Excluded(&n) => Some(n.saturating_sub(1)),
                Bound::Unbounded => None,
            };
            let message = match text_width {
                w if w < range_min => {
                    format!("Input width ({w}) is smaller than minimum ({range_min})")
                }
                w if range_max.is_some_and(|max| w > max) => {
                    format!(
                        "Input width ({w}) is larger than maximum ({})",
                        range_max.unwrap()
                    )
                }
                _ => "Invalid input width.".to_string(),
            };
            Err(message)
        })
    }
    pub(super) fn get_typing(
        &self,
        h: u16,
        c: u16,
        curr_input: Option<&str>,
    ) -> EnterResult<String> {
        get_input_text_bar(self.enter_require.textbar_outfit, h, c, curr_input).and_then(|ans| {
            match self.enter_require.get_first_err(&ans) {
                Some(err_message) => InvalidEnter(err_message),
                None => OkEnter(ans),
            }
        })
    }
}
impl<'a> From<QuestionDetail<'a, TypingDetail<'a>>> for QuestionDetail<'a, EnterRequire<'a>> {
    fn from(q: QuestionDetail<'a, TypingDetail<'a>>) -> Self {
        QuestionDetail {
            hint: q.hint,
            curr_input: q.curr_input,
            enter_require: EnterRequire::Typing(q.enter_require),
        }
    }
}
