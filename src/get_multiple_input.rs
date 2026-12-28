use crate::EnterResult;
use crate::EnterResult::InvalidEnter;
use crate::EnterResult::OkEnter;
use crate::EnterResult::Quit;
use crate::Guard;
use crate::RawGuard;
use crate::check_environment;
use crate::get_input::TextBarOutfit;
use crate::get_input::get_input_text_bar;
use crate::get_multiple_input::EnterRequire::{MultipleChoice, Typing};
use crate::get_multiple_input::MenuOptionIdxOrText::Text;
use crate::menu::{MenuOutfit, menu};
use crate::print_flush;
use crate::{get_input::get_key, get_multiple_input::MenuOptionIdxOrText::Idx};
use crossterm::{event::KeyCode, terminal};
use std::ops::Bound;
use std::ops::RangeBounds;
use std::rc::Rc;
use std::{
    borrow::Cow,
    collections::VecDeque,
    fmt::{self, Write as _},
    io::{Write, stdout},
};
use unicode_width::UnicodeWidthStr;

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
#[derive(Debug, Clone, Copy, Hash)]
enum MenuOptionIdxOrText<'a> {
    Idx(usize),
    Text(&'a str),
}
#[derive(Clone)]
struct SpecialOptionCallFn<'a> {
    option: MenuOptionIdxOrText<'a>,
    call_when_match: Rc<dyn Fn(u16, u16) -> EnterResult<String> + 'static>,
}
impl fmt::Debug for SpecialOptionCallFn<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("SpecialOptionCallFn")
            .field("option", &self.option)
            .field("call_when_match", &"<closure>")
            .finish()
    }
}
#[derive(Debug, Clone)]
struct MultipleChoiceDetail<'a> {
    menu_title: &'a str,
    menu_outfit: MenuOutfit<'a>,
    choices: &'a [&'a str],
    special_options: Vec<SpecialOptionCallFn<'a>>,
}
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
#[derive(Debug, Clone)]
enum EnterRequire<'a> {
    Typing(TypingDetail<'a>),
    MultipleChoice(MultipleChoiceDetail<'a>),
}
impl<'a> EnterRequire<'a> {
    fn new_typing(textbar_outfit: TextBarOutfit<'a>) -> Self {
        EnterRequire::Typing(TypingDetail {
            textbar_outfit,
            requires: Vec::new(),
        })
    }
    fn new_menu(menu_title: &'a str, menu_outfit: MenuOutfit<'a>, choices: &'a [&'a str]) -> Self {
        EnterRequire::MultipleChoice(MultipleChoiceDetail {
            menu_outfit,
            choices,
            menu_title,
            special_options: Vec::new(),
        })
    }
}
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
        self
    }
    fn get_typing(&self, typing_detial: &TypingDetail<'a>, h: u16, c: u16) -> EnterResult<String> {
        get_input_text_bar(typing_detial.textbar_outfit, h, c, Some(&self.curr_input)).and_then(
            |ans| match typing_detial.get_first_err(&ans) {
                Some(err_message) => InvalidEnter(err_message),
                None => OkEnter(ans),
            },
        )
    }
    fn get_mc(mc_data: &MultipleChoiceDetail<'a>, h: u16, c: u16) -> EnterResult<String> {
        menu(
            mc_data.menu_outfit,
            mc_data.choices,
            h,
            c,
            mc_data.menu_title,
        )
        .and_then(|idx| {
            for special_option in &mc_data.special_options {
                let is_match = match special_option.option {
                    Idx(opt_idx) => opt_idx == idx,
                    Text(opt) => opt == mc_data.choices[idx],
                };
                if is_match {
                    return (special_option.call_when_match)(h, c);
                }
            }
            OkEnter(mc_data.choices[idx].into())
        })
    }
    /// Reads and validates user input at `(h, c)`, storing the valid answer
    ///
    /// * h = the y coordinate of the input box in the terminal
    /// * c = the x coordinate of the input box in the terminal
    pub fn get_input(&mut self, h: u16, c: u16) -> EnterResult<()> {
        let result = match &self.enter_require {
            EnterRequire::Typing(a) => self.get_typing(a, h, c),
            EnterRequire::MultipleChoice(a) => Self::get_mc(a, h, c),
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
        self.curr_input.clear()
    }
    /// get user answer
    pub fn answer(&self) -> &str {
        &self.curr_input.trim()
    }
}
fn get_all_is_pass(all_questions: &[&mut QuestionDetail]) -> Vec<bool> {
    all_questions
        .iter()
        .map(|question| match &question.enter_require {
            Typing(typ_detial) => typ_detial.get_first_err(&question.curr_input).is_none(),
            MultipleChoice(_) => !question.curr_input.is_empty(),
        })
        .collect()
}
fn get_multiple_input_base<F: Fn()>(
    show_img: F,
    all_questions: &mut [&mut QuestionDetail],
    quit_key: KeyCode,
) -> EnterResult<()> {
    check_environment();
    let _rg = RawGuard::new();
    let _layer_guard = Guard::new(|| {
        print_flush("\x1b[?1049l\x1b[?7h");
    });
    let max_idx = all_questions.len();
    let mut is_all_pass = get_all_is_pass(all_questions);
    let mut curr_idx = 0;
    let mut err_messagesc = "".to_string();
    let mut curr_height: u16 = 2;
    let mut enter_box_c: Vec<u16> = Vec::with_capacity(all_questions.len());
    let mut enter_box_h: Vec<u16> = Vec::with_capacity(all_questions.len());
    let hints_real_h: Vec<u16> = all_questions
        .iter()
        .map(|question| {
            let old_height = curr_height;
            curr_height += 1 + question.hint.lines().count() as u16;
            enter_box_h.push(curr_height - 2);
            enter_box_c.push(
                question
                    .hint
                    .lines()
                    .last()
                    .map(|last_line| {
                        if enter_box_h[enter_box_h.len() - 1] != 1 {
                            // if too long go to next line will have 3 more space so trim start
                            last_line.trim_start().width() as u16
                        } else {
                            last_line.width() as u16
                        }
                    })
                    .unwrap_or(1),
            );
            old_height
        })
        .collect();
    let finish_h = curr_height;
    print_flush("\x1b[?1049h\x1b[?25l\x1b[?7l");
    let mut text_buff = String::new();
    loop {
        let _ = terminal::enable_raw_mode();
        text_buff.clear();
        text_buff.push_str("\x1b[2J");
        all_questions
            .iter()
            .enumerate()
            .for_each(|(idx, question)| {
                let hint = &question.hint;
                let user_input = &question.curr_input;
                text_buff.push_str(&format!(
                    "\x1b[{};1H\x1b[{}m{}. {hint}{}\x1b[0m\x1b[7h",
                    hints_real_h[idx],
                    if curr_idx == idx { 1 } else { 90 },
                    idx + 1,
                    user_input,
                ))
            });
        text_buff.push_str(&format!(
            "\x1b[{};1H\x1b[{}mFinish\x1b[0m
            \x1b[90m\x1b[2m
            \r[a / d]:left/right [w/s]:up/down
            \r[Enter]:select     [{}]:quit\x1b[0m
            \r\x1b[K\x1b[1G\x1b[5m{err_messagesc}\x1b[0m",
            finish_h,
            if curr_idx == max_idx { 1 } else { 90 },
            quit_key,
        ));
        show_img();
        print_flush(&text_buff);
        match get_key() {
            Some(a) if !a.is_release() => match a.code {
                key if key == quit_key => {
                    return Quit;
                }
                key if key == KeyCode::Enter => {
                    if curr_idx == max_idx {
                        let all_non_pass: Vec<usize> = is_all_pass
                            .iter()
                            .enumerate()
                            .filter_map(|(idx, pass)| if !pass { Some(idx + 1) } else { None })
                            .collect();
                        if all_non_pass.is_empty() {
                            return OkEnter(());
                        }
                        err_messagesc = format!(
                            "Question(s): \x1b[1m\x1b[38;2;245;232;183m{}\x1b[39m\x1b[22m \
                            isnt pass yet. \r\nPlease check them!",
                            all_non_pass
                                .iter()
                                .map(|idk| idk.to_string())
                                .collect::<Vec<String>>()
                                .join(", ")
                        );
                        continue;
                    }
                    let ans = all_questions[curr_idx]
                        .get_input(enter_box_h[curr_idx], enter_box_c[curr_idx] + 2);
                    match ans {
                        OkEnter(_) => {
                            is_all_pass[curr_idx] = true;
                            err_messagesc = "".to_string();
                        }
                        InvalidEnter(msg) => {
                            err_messagesc = msg;
                            is_all_pass[curr_idx] = false;
                        }
                        _ => continue,
                    }
                }
                key if key == KeyCode::Char('w') || key == KeyCode::Up => {
                    curr_idx = if curr_idx == 0 { max_idx } else { curr_idx - 1 }
                }
                key if key == KeyCode::Char('s') || key == KeyCode::Down => {
                    curr_idx = if curr_idx == max_idx { 0 } else { curr_idx + 1 }
                }
                _ => continue,
            },
            _ => continue,
        }
    }
}
fn auto_split_hint(all_questions: &mut [&mut QuestionDetail], max_width: u16) {
    let text_buff_capacity = max_width as usize * 2;
    for question in all_questions.iter_mut() {
        if question.hint.width() > max_width as usize {
            let mut text_buff = String::with_capacity(text_buff_capacity);
            let hint_words = question.hint.split(" ").collect::<Vec<&str>>();
            let mut start = 0;
            let mut curr_width = hint_words[0].width();
            for idx in 1..hint_words.len() {
                let next_width = curr_width + hint_words[idx].width() + 1;
                if next_width < max_width as usize {
                    curr_width = next_width;
                    continue;
                }
                // add 3 space because i want all lines are same place
                // since get multiple input will add a "n. " while is exactly 3 space
                text_buff.push_str(&format!(
                    "   {} \r\n",
                    hint_words[start..idx].join(" ").trim_end()
                ));
                start = idx;
                curr_width = hint_words[idx].width();
            }
            if start < hint_words.len() {
                text_buff.push_str(&format!(
                    "   {} ",
                    &hint_words[start..].join(" ").trim_end()
                ));
            }
            // trim start here because first one if add 3 space + "n. " will turn to 6 so trim it
            question.hint = Cow::Owned(text_buff.trim_start().to_string());
        }
    }
}
fn get_page_option_range_if_too_long<'a>(
    all_questions: &mut [&mut QuestionDetail],
    max_height: u16,
    max_width: u16,
) -> Vec<(u16, u16)> {
    let max_height = max_height.max(3);
    let max_width = max_width.max(16);
    auto_split_hint(all_questions, max_width);
    let questions_amount = all_questions.len();
    let mut new_page_idxs: Vec<(u16, u16)> = vec![];
    let mut curr_height = 1;
    let mut start_idx = 0;
    for (idx, question) in all_questions.iter().enumerate() {
        let next_height = curr_height + 1 + question.hint.lines().count();
        if next_height as u16 <= max_height || idx as u16 == start_idx {
            curr_height = next_height;
            continue;
        }
        curr_height = next_height - curr_height;
        new_page_idxs.push((start_idx, (idx - 1) as u16));
        start_idx = idx as u16;
    }
    if (start_idx as usize) < questions_amount {
        new_page_idxs.push((start_idx, questions_amount as u16 - 1))
    }

    new_page_idxs
}
fn get_multiple_input_fixed_size_base<F: Fn()>(
    show_img: F,
    all_questions: &mut [&mut QuestionDetail],
    quit_key: KeyCode,
    max_height: u16,
    max_width: u16,
    menu_outfit: MenuOutfit,
) -> EnterResult<()> {
    let _close_7_n_layer_guard = Guard::new(|| {
        print_flush("\x1b[?1049l\x1b[?7h");
    });
    print_flush("\x1b[7l");
    let this_menu_outfit = menu_outfit.max_choices_per_page(max_height / 2);
    let one_page_questions =
        get_page_option_range_if_too_long(all_questions, max_height, max_width);
    if one_page_questions.len() <= 1 {
        return get_multiple_input_base(show_img, all_questions, quit_key);
    }
    let mut options_not_str: Vec<String> = vec![];
    for (idx, curr_page_idx) in one_page_questions.iter().enumerate() {
        let (start_idx, end_idx) = curr_page_idx;
        options_not_str.push(format!("{idx}. Questions {start_idx}-{end_idx}"));
    }
    let mut options = options_not_str
        .iter()
        .map(|s| s.as_str())
        .collect::<Vec<&str>>();
    options.push("Finish");
    let mut is_all_pages_pass: Vec<bool> = one_page_questions
        .iter()
        .map(|(s_idx, e_idx)| {
            !get_all_is_pass(&all_questions[(*s_idx as usize)..=(*e_idx as usize)])
                .iter()
                .any(|pass| !pass)
        })
        .collect();
    loop {
        print_flush("\x1b[?1049h\x1b[2J");
        let option = menu(
            this_menu_outfit,
            &options,
            1,
            1,
            "Please Select One Page\r\nto answer questions",
        );
        if let Quit = option {
            return Quit;
        }
        if let OkEnter(o) = option {
            if o != one_page_questions.len() {
                let (start_idx, end_idx) = one_page_questions[o];
                let result = get_multiple_input_base(
                    &show_img,
                    &mut all_questions[(start_idx as usize)..=(end_idx as usize)],
                    quit_key,
                );
                if let OkEnter(_) = result {
                    is_all_pages_pass[o] = true;
                }
                if let InvalidEnter(_) = result {
                    is_all_pages_pass[o] = false;
                }
            } else {
                let all_non_pass: Vec<usize> = is_all_pages_pass
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, pass)| if !pass { Some(idx) } else { None })
                    .collect();
                if all_non_pass.is_empty() {
                    return OkEnter(());
                }
                println!(
                    "\x1b[?1049h\x1b[2J\x1b[1H\
                    Page(s): \x1b[1m\x1b[38;2;245;232;183m{}\x1b[0m isnt pass yet. \r\nPlease check them\
                    \r\nPlease enter any key to continue.",
                    all_non_pass
                        .iter()
                        .map(|idx| options[*idx].split(".").next().unwrap_or(""))
                        .collect::<Vec<&str>>()
                        .join(", ")
                );
                get_key();
                print_flush("\x1b[?1049l");
            }
        }
    }
}

/// Shows the hints from the [`QuestionDetail`] automatically.
///
/// Run [`QuestionDetail::get_input`] when user press enter while highlighting the question's hint.
///
/// # Panics
///
/// Panics when the runtime environment is not an interactive terminal.
///
/// # Examples
///
/// ```no_run
/// use tamettui::{KeyCode, TextBarOutfit, MenuOutfit, QuestionDetail, get_multiple_input};
///
/// let tbo = TextBarOutfit::default();
/// let mo = MenuOutfit::default();
/// let dummy = ["dummy1", "dummy2"];
/// let mut q1 = QuestionDetail::new_typing("Q1 > ", tbo);
/// let mut q2 = QuestionDetail::new_menu("Q2 > ", mo, &dummy);
///
/// let result = get_multiple_input(KeyCode::Esc, &mut [&mut q1, &mut q2]);
/// ```
///
/// Use [`inputs!`] to save your time!
pub fn get_multiple_input(
    quit_key: KeyCode,
    all_questions: &mut [&mut QuestionDetail],
) -> EnterResult<()> {
    get_multiple_input_base(|| (), all_questions, quit_key)
}
/// Same as [`get_multiple_input`], but also renders a [`Picture`].
///
/// Use [`inputspic!`] to save your time!
pub fn get_multiple_input_picture(
    quit_key: KeyCode,
    picture: &Picture,
    all_questions: &mut [&mut QuestionDetail],
) -> EnterResult<()> {
    get_multiple_input_base(|| picture.show_img(), all_questions, quit_key)
}
/// Same as [`get_multiple_input`], but limits the size of the questions.
///
/// * Hint that longer than c will across into next line until it is equal or smaller than c.
/// * Question that longer than h will across into next page. (using menu to browse all pages)
///
/// * h = max height
/// * c = max width
///
/// use [`inputs_fixed!`] to save your time!
pub fn get_multiple_input_fixed_size(
    quit_key: KeyCode,
    all_questions: &mut [&mut QuestionDetail],
    h: u16,
    c: u16,
    menu_outfit: MenuOutfit,
) -> EnterResult<()> {
    get_multiple_input_fixed_size_base(|| (), all_questions, quit_key, h, c, menu_outfit)
}
/// Same as [`get_multiple_input_fixed_size`], but also renders a [`Picture`].
///
/// Use [`inputspic_fixed!`] to save your time!
pub fn get_multiple_input_picture_fixed_size(
    quit_key: KeyCode,
    picture: &Picture,
    all_questions: &mut [&mut QuestionDetail],
    h: u16,
    c: u16,
    menu_outfit: MenuOutfit,
) -> EnterResult<()> {
    get_multiple_input_fixed_size_base(
        || picture.show_img(),
        all_questions,
        quit_key,
        h,
        c,
        menu_outfit,
    )
}

// Question Detial Create stuffs
impl<'a> QuestionDetail<'a> {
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
        let enter_require = EnterRequire::new_typing(textbar_outfit);
        QuestionDetail {
            enter_require,
            hint: Cow::Borrowed(hint),
            curr_input: String::new(),
        }
    }
    /// Changes `textbar_outfit` of the question
    pub fn textbar_outfit(mut self, textbar_outfit: TextBarOutfit<'a>) -> Self {
        if let Typing(typ) = &mut self.enter_require {
            typ.textbar_outfit = textbar_outfit
        }
        self
    }
    /// Adds custom condition to text input question.
    ///
    /// For more detail, please proceed to [`QuestionDetail::new_typing`]
    pub fn with_require<F>(mut self, require: F) -> Self
    where
        F: Fn(&str) -> Result<(), String> + 'a,
    {
        if let Typing(typ) = &mut self.enter_require {
            typ.requires.push(Rc::new(require));
        }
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
}
impl<'a> QuestionDetail<'a> {
    /// Creates Multiple-choice Quesetion
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use tamettui::{QuestionDetail, MenuOutfit, TextBarOutfit};
    ///
    /// let mo = MenuOutfit::default();
    /// let tbo = TextBarOutfit::default();
    /// let genders = ["Male", "Female", "Other", "N/A"];
    /// let mut gender = QuestionDetail::new_menu(
    /// "Please choose your gender (try 'Other'!) ",
    ///  MenuOutfit::witchspring_r(),
    /// &["Male", "Female", "Other", "N/A"],
    /// )
    /// .menu_outfit(mo)
    /// .choices(&genders)
    /// .on_select("Other", |h, c| {
    /// get_input_text_bar(tbo, h, c, None)
    /// });
    /// ```
    pub fn new_menu(hint: &'a str, menu_outfit: MenuOutfit<'a>, choices: &'a [&'a str]) -> Self {
        let enter_require = EnterRequire::new_menu("", menu_outfit, choices);
        QuestionDetail {
            enter_require,
            hint: Cow::Borrowed(hint),
            curr_input: String::new(),
        }
    }
    /// Changes the `menu_outfit` of the mc question and return Self
    ///
    /// For more detail, please proceed to [`QuestionDetail::new_menu`]
    pub fn menu_outfit(mut self, menu_outfit: MenuOutfit<'a>) -> Self {
        if let MultipleChoice(mc) = &mut self.enter_require {
            mc.menu_outfit = menu_outfit
        }
        self
    }
    /// Changes the choices of the multiple-choice question
    ///
    /// For more detail, please proceed to [`QuestionDetail::new_menu`]
    pub fn choices(mut self, choices: &'a [&'a str]) -> Self {
        if let MultipleChoice(mc) = &mut self.enter_require {
            mc.choices = choices
        }
        self
    }
    /// Marks the special option by the `option's text` and run custom fn
    ///
    /// # Panics
    ///
    /// panics when menu options does not include option.
    ///  
    /// For more detail, please proceed to [`QuestionDetail::new_menu`]
    pub fn on_select<F>(mut self, option: &'a str, action: F) -> Self
    where
        F: Fn(u16, u16) -> EnterResult<String> + 'static,
    {
        if let MultipleChoice(mc) = &mut self.enter_require {
            if !mc.choices.contains(&option) {
                panic!(
                    "\x1b[31m[Err In .on_select()]\x1b[0m Options: {:?} does not include Option: [{}]",
                    mc.choices, option
                );
            }
            mc.special_options.push(SpecialOptionCallFn {
                option: Text(option),
                call_when_match: Rc::new(action),
            });
        }
        self
    }
    /// Same as [`QuestionDetail::on_select`], but marks the special option by the `option's index`.
    ///
    /// # Panics
    ///
    /// panics when menu idx out of menu options index
    ///
    /// not recommend to use idx unless you are smart python coder.
    pub fn on_select_idx<F>(mut self, idx: usize, action: F) -> Self
    where
        F: Fn(u16, u16) -> EnterResult<String> + 'static,
    {
        if let MultipleChoice(mc) = &mut self.enter_require {
            if mc.choices.len() <= idx {
                panic!(
                    "\x1b[31m[Err In .on_select_idx()]\x1b[0m index: [{}] is out of the max menu index: [{}]",
                    idx,
                    mc.choices.len().saturating_sub(1)
                );
            }
            mc.special_options.push(SpecialOptionCallFn {
                option: Idx(idx),
                call_when_match: Rc::new(action),
            });
        }
        self
    }
}
