use crate::get_input::EnterResult::{InvalidEnter, OkEnter, Quit};
use crate::get_input::{EnterResult, RawGuard, TextBarOutfit, get_input_text_bar, get_key};
use crate::get_multiple_input::EnterRequire::{MultipleChoice, Typing};
use crate::menu::{MenuOutfit, menu};
use crossterm::event::KeyCode;
use crossterm::terminal;
use std::borrow::Cow;
use std::collections::VecDeque;
use std::fmt::{self, Write as _};
use std::io::{Write, stdout};
use unicode_width::UnicodeWidthStr;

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Picture<'a> {
    png_base64: &'a str,
    h: u16,
    c: u16,
    size: u16,
}
impl<'a> Picture<'a> {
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
        println!("{full_message}");
    }
}
#[derive(Debug, Clone, Copy)]
struct MultipleChoiceDetail<'a> {
    menu_title: &'a str,
    menu_outfit: MenuOutfit<'a>,
    choices: &'a [&'a str],
    special_option_idx: Option<usize>,
    call_when_special: Option<fn(h: u16, c: u16) -> EnterResult<String>>,
}
#[derive(Debug, Clone, Copy)]
struct TypingDetail<'a> {
    textbar_outfit: TextBarOutfit<'a>,
    require: fn(&str) -> bool,
    wrong_input_show_this: &'a str,
}
#[derive(Debug, Clone, Copy)]
enum EnterRequire<'a> {
    Typing(TypingDetail<'a>),
    MultipleChoice(MultipleChoiceDetail<'a>),
}
#[derive(Debug, Clone)]
pub struct QuestionDetail<'a> {
    enter_require: EnterRequire<'a>,
    pub hint: Cow<'a, str>,
    curr_input: String,
}
impl fmt::Display for QuestionDetail<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.curr_input)
    }
}

impl<'a> QuestionDetail<'a> {
    pub fn hint(mut self, hint: &'a str) -> Self {
        self.hint = Cow::Borrowed(hint);
        self
    }
    pub fn with_empty_input(mut self) -> Self {
        self.curr_input.clear();
        self
    }
    pub fn clear_curr_input(&mut self) {
        self.curr_input.clear();
    }
    fn get_typing(&self, typing_detial: TypingDetail, h: u16, c: u16) -> EnterResult<String> {
        let result = get_input_text_bar(typing_detial.textbar_outfit, h, c, Some(&self.curr_input));
        if let OkEnter(r) = &result {
            if (typing_detial.require)(&r) {
                return OkEnter(r.to_string());
            } else {
                return InvalidEnter;
            }
        }
        result
    }
    fn get_mc(mc_data: MultipleChoiceDetail, h: u16, c: u16) -> EnterResult<String> {
        let result = menu(
            mc_data.menu_outfit,
            mc_data.choices,
            h,
            c,
            mc_data.menu_title,
        );

        match (
            result,
            mc_data.special_option_idx,
            mc_data.call_when_special,
        ) {
            (OkEnter(selected), Some(special), Some(call_me)) => {
                if selected == special {
                    (call_me)(h, c)
                } else {
                    OkEnter(mc_data.choices[selected].to_string())
                }
            }
            (Quit, _, _) => Quit,
            _ => InvalidEnter,
        }
    }
    pub fn get_input(&mut self, h: u16, c: u16) -> EnterResult<()> {
        let result = match &self.enter_require {
            EnterRequire::Typing(a) => self.get_typing(*a, h, c),
            EnterRequire::MultipleChoice(a) => Self::get_mc(*a, h, c),
        };
        match result {
            OkEnter(r) => {
                self.curr_input = r;
                OkEnter(())
            }
            Quit => Quit,
            InvalidEnter => InvalidEnter,
        }
    }
}
fn get_all_is_pass(all_questions: &[&mut QuestionDetail]) -> Vec<bool> {
    all_questions
        .iter()
        .map(|question| match &question.enter_require {
            Typing(typ_detial) => (typ_detial.require)(&question.curr_input),
            MultipleChoice(_) => !question.curr_input.is_empty(),
        })
        .collect()
}
fn get_multiple_input_base<F: Fn()>(
    show_img: F,
    all_questions: &mut [&mut QuestionDetail],
    quit_key: KeyCode,
) -> EnterResult<()> {
    let _rg = RawGuard::new();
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
    loop {
        let _ = terminal::enable_raw_mode();
        let mut full_text_of_hints = "\x1b[?1049h\x1b[?25l\x1b[2J\x1b[?7l".to_string();
        all_questions
            .iter()
            .enumerate()
            .for_each(|(idx, question)| {
                let hint = &question.hint;
                let user_input = &question.curr_input;
                full_text_of_hints.push_str(&format!(
                    "\x1b[{};1H\x1b[{}m{}. {hint}{}\x1b[0m\x1b[7h",
                    hints_real_h[idx],
                    if curr_idx == idx { 1 } else { 90 },
                    idx + 1,
                    user_input,
                ))
            });
        full_text_of_hints.push_str(&format!(
            "\x1b[{};1H\x1b[{}mFinish\x1b[0m
            \x1b[90m\x1b[2m
            \r[a / d]:left/right [w/s]:up/down
            \r[Enter]:select     [{}]:quit\x1b[0m
            \r\x1b[K\x1b[1G\x1b[5m{err_messagesc}\x1b[0m",
            finish_h,
            if curr_idx == max_idx { 1 } else { 90 },
            quit_key,
        ));
        print!("{full_text_of_hints}");
        show_img();
        let _ = stdout().flush();
        match get_key() {
            Some(a) if !a.is_release() => match a.code {
                key if key == quit_key => {
                    println!("\x1b[?1049l");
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
                            print!("\x1b[?1049l");
                            let _ = stdout().flush();
                            return OkEnter(());
                        }
                        err_messagesc = format!(
                            "Question(s): \x1b[1m\x1b[38;2;245;232;183m{}\x1b[39m\x1b[22m \
                            isnt pass yet. \r\nPlease check them\
                            \r\nPlease enter any key to continue.",
                            all_non_pass
                                .iter()
                                .map(|idk| idk.to_string())
                                .collect::<Vec<String>>()
                                .join(", ")
                        );
                        continue;
                    }
                    let ans = all_questions[curr_idx]
                        .get_input(enter_box_h[curr_idx] as u16, enter_box_c[curr_idx] + 2);
                    match ans {
                        OkEnter(_) => {
                            is_all_pass[curr_idx] = true;
                            err_messagesc = "".to_string();
                        }
                        InvalidEnter => {
                            if let Typing(typ) = &all_questions[curr_idx].enter_require {
                                err_messagesc = typ.wrong_input_show_this.to_string();
                            }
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
    let one_page_questions_range =
        get_page_option_range_if_too_long(all_questions, max_height, max_width);
    if one_page_questions_range.len() <= 1 {
        return get_multiple_input_base(show_img, all_questions, quit_key);
    }
    let mut options_not_str: Vec<String> = vec![];
    for (idx, curr_page_idx) in one_page_questions_range.iter().enumerate() {
        let (start_idx, end_idx) = curr_page_idx;
        options_not_str.push(format!("{idx}. Questions {start_idx}-{end_idx}"));
    }
    let mut options = options_not_str
        .iter()
        .map(|s| s.as_str())
        .collect::<Vec<&str>>();
    options.push("Finish");
    let mut is_all_pages_pass: Vec<bool> = one_page_questions_range
        .iter()
        .map(|(s_idx, e_idx)| {
            !get_all_is_pass(&all_questions[(*s_idx as usize)..=(*e_idx as usize)])
                .iter()
                .any(|pass| !pass)
        })
        .collect();
    loop {
        print!("\x1b[?1049h\x1b[2J");
        let _ = stdout().flush();
        let option = menu(
            menu_outfit,
            &options,
            1,
            1,
            "Please Select One Page\r\nto answer questions",
        );
        if let Quit = option {
            return Quit;
        }
        if let OkEnter(o) = option {
            if o != one_page_questions_range.len() {
                let (start_idx, end_idx) = one_page_questions_range[o];
                let result = get_multiple_input_base(
                    &show_img,
                    &mut all_questions[(start_idx as usize)..=(end_idx as usize)],
                    quit_key,
                );
                if let OkEnter(_) = result {
                    is_all_pages_pass[o] = true;
                }
                if let InvalidEnter = result {
                    is_all_pages_pass[o] = false;
                }
            } else {
                let all_non_pass: Vec<usize> = is_all_pages_pass
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, pass)| if !pass { Some(idx) } else { None })
                    .collect();
                if all_non_pass.is_empty() {
                    print!("\x1b[?1049l");
                    let _ = stdout().flush();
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
                println!("\x1b[?1049l");
            }
        }
    }
}

pub fn get_multiple_input(
    quit_key: KeyCode,
    all_questions: &mut [&mut QuestionDetail],
) -> EnterResult<()> {
    get_multiple_input_base(|| (), all_questions, quit_key)
}
pub fn get_multiple_input_picture(
    quit_key: KeyCode,
    picture: &Picture,
    all_questions: &mut [&mut QuestionDetail],
) -> EnterResult<()> {
    get_multiple_input_base(|| picture.show_img(), all_questions, quit_key)
}

pub fn get_multiple_input_fixed_size(
    quit_key: KeyCode,
    all_questions: &mut [&mut QuestionDetail],
    h: u16,
    c: u16,
    menu_outfit: MenuOutfit,
) -> EnterResult<()> {
    get_multiple_input_fixed_size_base(|| (), all_questions, quit_key, h, c, menu_outfit)
}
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
impl<'a> EnterRequire<'a> {
    fn new_typing(
        textbar_outfit: TextBarOutfit<'a>,
        wrong_input_show_this: &'a str,
        require: fn(&str) -> bool,
    ) -> Self {
        EnterRequire::Typing(TypingDetail {
            textbar_outfit,
            require,
            wrong_input_show_this,
        })
    }
    fn new_menu(
        menu_title: &'a str,
        menu_outfit: MenuOutfit<'a>,
        choices: &'a [&'a str],
        special_option_idx: Option<usize>,
        call_when_special: Option<fn(u16, u16) -> EnterResult<String>>,
    ) -> Self {
        EnterRequire::MultipleChoice(MultipleChoiceDetail {
            menu_outfit,
            choices,
            menu_title,
            special_option_idx,
            call_when_special,
        })
    }
}
impl<'a> QuestionDetail<'a> {
    pub fn textbar_outfit(mut self, textbar_outfit: TextBarOutfit<'a>) -> Self {
        if let Typing(typ) = &mut self.enter_require {
            typ.textbar_outfit = textbar_outfit
        }
        self
    }
    pub fn with_require(
        mut self,
        require: fn(&str) -> bool,
        wrong_input_show_this: &'a str,
    ) -> Self {
        if let Typing(typ) = &mut self.enter_require {
            typ.require = require;
            typ.wrong_input_show_this = wrong_input_show_this;
        }
        self
    }
    pub fn new_typing(hint: &'a str, textbar_outfit: TextBarOutfit<'a>) -> Self {
        let enter_require = EnterRequire::new_typing(textbar_outfit, "", |_| true);
        QuestionDetail {
            enter_require,
            hint: Cow::Borrowed(hint),
            curr_input: String::new(),
        }
    }
}
impl<'a> QuestionDetail<'a> {
    pub fn menu_outfit(mut self, menu_outfit: MenuOutfit<'a>) -> Self {
        if let MultipleChoice(mc) = &mut self.enter_require {
            mc.menu_outfit = menu_outfit
        }
        self
    }
    pub fn choices(mut self, choices: &'a [&'a str]) -> Self {
        if let MultipleChoice(mc) = &mut self.enter_require {
            mc.choices = choices
        }
        self
    }
    pub fn with_special(
        mut self,
        special_option_idx: usize,
        call_when_special: fn(u16, u16) -> EnterResult<String>,
    ) -> Self {
        if let MultipleChoice(mc) = &mut self.enter_require {
            mc.special_option_idx = Some(special_option_idx);
            mc.call_when_special = Some(call_when_special);
        }
        self
    }
    pub fn new_menu(hint: &'a str, menu_outfit: MenuOutfit<'a>, choices: &'a [&'a str]) -> Self {
        let enter_require = EnterRequire::new_menu("", menu_outfit, choices, None, None);
        QuestionDetail {
            enter_require,
            hint: Cow::Borrowed(hint),
            curr_input: "".to_string(),
        }
    }
}
