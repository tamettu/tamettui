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
struct SpecialOptionCallFn {
    option_idx: usize,
    call_when_match: Rc<dyn Fn(u16, u16) -> EnterResult<String> + 'static>,
}
impl fmt::Debug for SpecialOptionCallFn {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SpecialOptionCallFn")
            .field("option", &self.option_idx)
            .field("call_when_match", &"<closure>")
            .finish()
    }
}
#[derive(Debug, Clone)]
struct MultipleChoiceDetail<'a> {
    menu_outfit: MenuOutfit<'a>,
    choices: &'a [&'a str],
    special_options: Vec<SpecialOptionCallFn>,
}
//------ ------------ ------- ------ Typing ----------- ------------ ----------
#[derive(Clone)]
struct TypingDetail<'a> {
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
//------ ---------- ------- ---- Multiple Select ------- ----------- ----------
#[derive(Debug, Clone)]
struct MultiSelectDetail<'a> {
    menu_outfit: MenuOutfit<'a>,
    choices: &'a [&'a str],
    select_limit: (Bound<usize>, Bound<usize>),
    conflicts: Vec<(usize, Vec<usize>)>,
    curr_input: Vec<usize>,
}
//------ ------------ -------- Enter Require ----------- ---------- -----------
#[derive(Debug, Clone)]
enum EnterRequire<'a> {
    Typing(TypingDetail<'a>),
    MultipleChoice(MultipleChoiceDetail<'a>),
    MultiSelect(MultiSelectDetail<'a>),
}
impl<'a> EnterRequire<'a> {
    fn new_typing(textbar_outfit: TextBarOutfit<'a>) -> Self {
        EnterRequire::Typing(TypingDetail {
            textbar_outfit,
            requires: Vec::new(),
        })
    }
    fn new_menu(menu_outfit: MenuOutfit<'a>, choices: &'a [&'a str]) -> Self {
        EnterRequire::MultipleChoice(MultipleChoiceDetail {
            menu_outfit,
            choices,
            special_options: Vec::new(),
        })
    }
    fn new_multi_select(menu_outfit: MenuOutfit<'a>, choices: &'a [&'a str]) -> Self {
        EnterRequire::MultiSelect(MultiSelectDetail {
            menu_outfit,
            choices,
            select_limit: (Bound::Unbounded, Bound::Unbounded),
            conflicts: Vec::new(),
            curr_input: Vec::new(),
        })
    }
}
//------ ------------ ---------- Question Detail ------- ------------ ----------
/// Defines question for [`get_multiple_input_base`] -- Implements [`std::fmt::Display`] to format the answer.
///
/// * Create a Text input question: [`QuestionDetail::new_typing`]
/// * Create a Multiple-choice question: [`QuestionDetail::new_menu`]
#[derive(Debug, Clone)]
pub struct QuestionDetail<'a> {
    enter_require: EnterRequire<'a>,
    /// Prompt of the question shown to the user
    pub hint: Cow<'a, str>,
    curr_input: String,
}
impl fmt::Display for QuestionDetail<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.curr_input)
    }
}

impl<'a> QuestionDetail<'a> {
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
        self.curr_input.clear();
        if let MultiSelect(ms) = &mut self.enter_require {
            ms.curr_input = Vec::new();
        }
        self
    }
    /// Reads and validates user input at `(h, c)`, storing the valid answer
    ///
    /// * h = the y coordinate of the input box in the terminal
    /// * c = the x coordinate of the input box in the terminal
    pub fn get_input(&mut self, h: u16, c: u16) -> EnterResult<()> {
        let result = match &mut self.enter_require {
            EnterRequire::Typing(a) => Self::get_typing(a, h, c, Some(&self.curr_input)),
            EnterRequire::MultipleChoice(a) => Self::get_mc(a, h, c),
            EnterRequire::MultiSelect(a) => Self::get_multi_select(a, h, c),
        };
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
        if let MultiSelect(ms) = &mut self.enter_require {
            ms.curr_input = Vec::new();
        }
    }
    /// get user answer
    pub fn answer(&self) -> String {
        if let EnterRequire::MultiSelect(ms) = &self.enter_require {
            ms.curr_input
                .iter()
                .map(|&c| ms.choices[c])
                .collect::<Vec<&str>>()
                .join(",")
        } else {
            self.curr_input.trim().to_string()
        }
    }
}
fn get_all_is_pass(all_questions: &[&mut QuestionDetail]) -> Vec<bool> {
    all_questions
        .iter()
        .map(|question| match &question.enter_require {
            Typing(typ_detial) => typ_detial.get_first_err(&question.curr_input).is_none(),
            MultipleChoice(_) => !question.curr_input.is_empty(),
            EnterRequire::MultiSelect(_) => !question.curr_input.is_empty(),
        })
        .collect()
}
