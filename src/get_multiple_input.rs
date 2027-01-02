mod get_multiple_input_core;
mod menu;
mod multi_select;
mod typing;
use crate::{
    EnterResult::{self, InvalidEnter, OkEnter, Quit},
    get_input::TextBarOutfit,
    get_multiple_input::EnterRequire::{MultiSelect, MultipleChoice, Typing},
    menu::MenuOutfit,
    print_flush,
};
pub use get_multiple_input_core::*;
use std::{
    borrow::Cow,
    collections::VecDeque,
    fmt::{self, Write as _},
    io::{Write, stdout},
    ops::Bound,
    rc::Rc,
};
//------ ----------- ------Traits for QuestionDetail ----- --------- ----------
#[doc(hidden)]
pub trait AnswerState {
    fn clear(&mut self) {}
    fn ans(&self, curr_input: &str) -> String {
        curr_input.trim().to_string()
    }
    fn get_ans(&mut self, h: u16, c: u16, curr_input: Option<&str>) -> EnterResult<String>;
}
//------ ------------- Search Mode for menu & multi-select --------- ----------
#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
enum SearchMode<'a> {
    NoSearch,
    WithSearch,
    WithCustomSearch(TextBarOutfit<'a>),
}
//------ ------------ ------- ------ Picture ---------- ------------ ----------
/// Defines the picture for [`get_multiple_input`] / [`inputspic!`] / [`inputspic_fixed!`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Picture<'a> {
    png_base64: &'a str,
    h: u16,
    c: u16,
    size: u16,
}
impl<'a> Picture<'a> {
    /// Creates a new [`Picture`].
    ///
    /// * png_base64 = `base64 -w 0 picture.png`,
    /// * h = the y coordinate of the picture in the terminal
    /// * c = the x coordinate of the picture in the terminal
    /// * size = the size of the picture
    pub fn new(png_base64: &'a str, h: u16, c: u16, size: u16) -> Self {
        Picture {
            png_base64,
            h,
            c,
            size,
        }
    }
    pub fn show_img(&self) {
        let mut full_message = String::with_capacity(self.png_base64.len());
        let mut cat_list_4kb = self
            .png_base64
            .as_bytes()
            .chunks(4096)
            .map(|c| std::str::from_utf8(c).unwrap_or("0"))
            .collect::<VecDeque<&str>>();
        let first = cat_list_4kb.pop_front().unwrap();
        let Some(end) = cat_list_4kb.pop_back() else {
            print!(
                "\x1b[{};{}H\x1b_Ga=T,f=100,c={},m=0;{first}\x1b\\",
                self.h, self.c, self.size
            );
            let _ = stdout().flush();
            return;
        };
        let _ = write!(
            full_message,
            "\x1b[{};{}H\x1b_Ga=T,f=100,c={},m=1;{first}\x1b\\",
            self.h, self.c, self.size
        );
        cat_list_4kb.iter().for_each(|cat| {
            let _ = write!(full_message, "\x1b_Gm=1;{cat}\x1b\\");
        });
        let _ = write!(full_message, "\x1b_Gm=0;{end}\x1b\\");
        print_flush(&full_message);
    }
}
//------ ------------ --------- Multiple Choice ------- ------------ ----------
#[derive(Clone)]
struct SpecialOptionCallFn<'a> {
    option_idx: usize,
    call_when_match: Rc<dyn Fn(u16, u16) -> EnterResult<String> + 'a>,
}
impl fmt::Debug for SpecialOptionCallFn<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SpecialOptionCallFn")
            .field("option", &self.option_idx)
            .field("call_when_match", &"<closure>")
            .finish()
    }
}
#[doc(hidden)]
#[derive(Debug, Clone)]
pub struct MultipleChoiceDetail<'a> {
    menu_outfit: MenuOutfit<'a>,
    choices: &'a [&'a str],
    special_options: Vec<SpecialOptionCallFn<'a>>,
    search_mode: SearchMode<'a>,
}
impl<'a> AnswerState for MultipleChoiceDetail<'a> {
    fn get_ans(&mut self, h: u16, c: u16, _curr_input: Option<&str>) -> EnterResult<String> {
        QuestionDetail::get_mc(self, h, c)
    }
}
//------ ------------ ------- ------ Typing ----------- ------------ ----------
#[doc(hidden)]
#[derive(Clone)]
pub struct TypingDetail<'a> {
    textbar_outfit: TextBarOutfit<'a>,
    requires: Vec<Rc<dyn Fn(&str) -> Result<(), String> + 'a>>,
}
impl fmt::Debug for TypingDetail<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TypingDetial")
            .field("text_bar_outfit", &self.textbar_outfit)
            .field("requires_count", &self.requires.len())
            .finish()
    }
}
impl<'a> TypingDetail<'a> {
    fn get_first_err(&self, input: &str) -> Option<String> {
        for require in self.requires.iter() {
            if let Err(msg) = (require)(input) {
                return Some(msg);
            }
        }
        None
    }
}
impl<'a> AnswerState for TypingDetail<'a> {
    fn get_ans(&mut self, h: u16, c: u16, curr_input: Option<&str>) -> EnterResult<String> {
        QuestionDetail::get_typing(self, h, c, curr_input)
    }
}
//------ ---------- ------- ---- Multiple Select ------- ----------- ----------
#[doc(hidden)]
#[derive(Debug, Clone)]
pub struct MultiSelectDetail<'a> {
    menu_outfit: MenuOutfit<'a>,
    choices: &'a [&'a str],
    select_limit: (Bound<usize>, Bound<usize>),
    conflicts: Vec<(usize, Vec<usize>)>,
    curr_selected: Vec<usize>,
    search_mode: SearchMode<'a>,
}
impl<'a> AnswerState for MultiSelectDetail<'a> {
    fn clear(&mut self) {
        self.curr_selected.clear();
    }
    fn ans(&self, _curr_input: &str) -> String {
        let mut result = String::new();
        self.curr_selected.iter().enumerate().for_each(|(i, &idx)| {
            if i > 0 {
                result.push_str(", ");
            }
            result.push_str(self.choices[idx]);
        });
        result
    }
    fn get_ans(&mut self, h: u16, c: u16, _curr_input: Option<&str>) -> EnterResult<String> {
        QuestionDetail::get_multi_select(self, h, c)
    }
}
//------ ------------ -------- Enter Require ----------- ---------- -----------
#[doc(hidden)]
#[derive(Debug)]
pub enum EnterRequire<'a, 'b> {
    Typing(&'b mut TypingDetail<'a>),
    MultipleChoice(&'b mut MultipleChoiceDetail<'a>),
    MultiSelect(&'b mut MultiSelectDetail<'a>),
}

impl<'a, 'b> AnswerState for EnterRequire<'a, 'b> {
    fn clear(&mut self) {
        match self {
            Typing(a) => a.clear(),
            MultiSelect(a) => a.clear(),
            MultipleChoice(a) => a.clear(),
        }
    }
    fn ans(&self, curr_input: &str) -> String {
        match self {
            Typing(a) => a.ans(curr_input),
            MultiSelect(a) => a.ans(curr_input),
            MultipleChoice(a) => a.ans(curr_input),
        }
    }
    fn get_ans(&mut self, h: u16, c: u16, curr_input: Option<&str>) -> EnterResult<String> {
        match self {
            EnterRequire::Typing(a) => a.get_ans(h, c, curr_input),
            EnterRequire::MultipleChoice(a) => a.get_ans(h, c, curr_input),
            EnterRequire::MultiSelect(a) => a.get_ans(h, c, curr_input),
        }
    }
}
//------ ------------ ---------- Question Detail ------- ------------ ----------
/// Defines question for [`get_multiple_input_base`] -- Implements [`std::fmt::Display`] to format the answer.
///
/// * Create a Text input question: [`QuestionDetail::new_typing`]
/// * Create a Multiple-choice question: [`QuestionDetail::new_menu`]
#[derive(Debug, Clone)]
pub struct QuestionDetail<'a, D> {
    /// Prompt of the question shown to the user
    pub hint: Cow<'a, str>,
    curr_input: String,
    enter_require: D,
}
impl<D> fmt::Display for QuestionDetail<'_, D> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.curr_input)
    }
}
impl<'a, D: AnswerState> QuestionDetail<'a, D> {
    /// Changes the hint of the question
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use tamettui::{TextBarOutfit, QuestionDetail};
    ///
    /// let tbo = TextBarOutfit::default();
    /// let question = QuestionDetail::new_typing("> ", tbo);
    /// // do something ...
    /// let question = question.hint("Please Enter Something > ");
    /// ```
    pub fn hint<S: Into<Cow<'a, str>>>(mut self, hint: S) -> Self {
        self.hint = hint.into();
        self
    }
    /// Return Self without old user input
    pub fn with_empty_input(mut self) -> Self {
        self.clear();
        self
    }
    /// Reads and validates user input at `(h, c)`, storing the valid answer
    ///
    /// * h = the y coordinate of the input box in the terminal
    /// * c = the x coordinate of the input box in the terminal
    pub fn get_input(&mut self, h: u16, c: u16) -> EnterResult<()> {
        let result = self.enter_require.get_ans(h, c, Some(&self.curr_input));
        match result {
            OkEnter(r) => {
                self.curr_input = r;
                OkEnter(())
            }
            Quit => Quit,
            InvalidEnter(msg) => InvalidEnter(msg),
        }
    }
    /// clear user old input
    pub fn clear(&mut self) {
        self.curr_input.clear();
        self.enter_require.clear();
    }
    /// get user answer
    pub fn answer(&self) -> String {
        self.enter_require.ans(&self.curr_input)
    }
}

/// Avoids your [`QuestionDetail`] being consumed after `get_multiple_input_*`
pub struct QuestionDetailShortLive<'a, 'b> {
    hint: Cow<'b, str>,
    curr_input: &'b mut String,
    enter_require: EnterRequire<'a, 'b>,
}
impl<'a, 'b> QuestionDetailShortLive<'a, 'b> {
    fn get_input(&mut self, h: u16, c: u16) -> EnterResult<()> {
        self.enter_require
            .get_ans(h, c, Some(self.curr_input))
            .map(|result| {
                *self.curr_input = result;
            })
    }
}
