use crate::get_input::EnterResult::{InvalidEnter, OkEnter, Quit};
use crate::get_input::{EnterResult, RawGuard, TextBarOutfit, get_input_text_bar, get_key};
use crate::get_multiple_input::EnterRequire::{MultipleChoice, Typing};
use crate::menu::{MenuOutfit, menu};
use crossterm::event::KeyCode;
use crossterm::terminal;
use std::collections::VecDeque;
use std::fmt::{self, Write as _};
use std::io::{Write, stdout};
use unicode_width::UnicodeWidthStr;

#[macro_export]
macro_rules! inputs {
    ($quit_key:expr, $picture:expr; $($item:ident),+$(,)?) =>{{
        let mut items = [$(&mut $item),+];
        $crate::get_multiple_input::get_multiple_input_picture($quit_key, $picture, &mut items)

    }};
    ($quit_key:expr; $($item:ident),+$(,)?) => {{
        let mut items = [$(&mut $item),+];
        $crate::get_multiple_input::get_multiple_input($quit_key, &mut items)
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
    menu_outfit: &'a MenuOutfit<'a>,
    choices: &'a [&'a str],
    special_option: Option<&'a str>,
    call_when_special: Option<fn(h: u16, c: u16) -> EnterResult<String>>,
}
#[derive(Debug, Clone, Copy)]
struct TypingDetail<'a> {
    textbar_outfit: &'a TextBarOutfit<'a>,
    require: fn(&str) -> bool,
    wrong_input_show_this: &'a str,
}
#[derive(Debug, Clone, Copy)]
enum EnterRequire<'a> {
    Typing(TypingDetail<'a>),
    MultipleChoice(MultipleChoiceDetail<'a>),
}
impl<'a> EnterRequire<'a> {
    fn new_typing(
        textbar_outfit: &'a TextBarOutfit,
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
        menu_outfit: &'a MenuOutfit,
        choices: &'a [&'a str],
        special_option: Option<&'a str>,
        call_when_special: Option<fn(u16, u16) -> EnterResult<String>>,
    ) -> Self {
        EnterRequire::MultipleChoice(MultipleChoiceDetail {
            menu_outfit,
            choices,
            special_option,
            call_when_special,
        })
    }
}
#[derive(Debug, Clone)]
pub struct QuestionDetail<'a> {
    enter_require: EnterRequire<'a>,
    pub hint: &'a str,
    curr_input: String,
}
impl fmt::Display for QuestionDetail<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.curr_input)
    }
}

impl<'a> QuestionDetail<'a> {
    pub fn new_typing(
        hint: &'a str,
        textbar_outfit: &'a TextBarOutfit,
        require: fn(&str) -> bool,
        wrong_input_show_this: &'a str,
    ) -> Self {
        let enter_require =
            EnterRequire::new_typing(textbar_outfit, wrong_input_show_this, require);
        QuestionDetail {
            enter_require,
            hint,
            curr_input: "".to_string(),
        }
    }
    pub fn new_menu(hint: &'a str, menu_outfit: &'a MenuOutfit, choices: &'a [&'a str]) -> Self {
        let enter_require = EnterRequire::new_menu(menu_outfit, choices, None, None);
        QuestionDetail {
            enter_require,
            hint,
            curr_input: "".to_string(),
        }
    }
    pub fn new_menu_with_special(
        hint: &'a str,
        menu_outfit: &'a MenuOutfit,
        choices: &'a [&'a str],
        special_option: Option<&'a str>,
        call_when_special: Option<fn(u16, u16) -> EnterResult<String>>,
    ) -> Self {
        let enter_require = EnterRequire::MultipleChoice(MultipleChoiceDetail {
            menu_outfit,
            choices,
            special_option,
            call_when_special,
        });
        QuestionDetail {
            enter_require,
            hint,
            curr_input: "".to_string(),
        }
    }

    pub fn clean_curr_input(&mut self) {
        self.curr_input.clear();
    }
    fn get_typing(&self, typing_detial: &TypingDetail, h: u16, c: u16) -> EnterResult<String> {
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
    fn get_mc(mc_data: &MultipleChoiceDetail, h: u16, c: u16) -> EnterResult<String> {
        let result = menu(mc_data.menu_outfit, mc_data.choices, h, c);
        if let (OkEnter(selected_option), Some(special_option)) // lsp it is too long!
        = (&result, mc_data.special_option)
        {
            if selected_option == special_option {
                match mc_data.call_when_special {
                    Some(call_me) => return (call_me)(h, c),
                    _ => return InvalidEnter,
                }
            }
        }
        result
    }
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
            InvalidEnter => InvalidEnter,
        }
    }
}
fn get_multiple_input_base<F: Fn()>(
    show_img: F,
    all_questions: &mut [&mut QuestionDetail],
    quit_key: KeyCode,
) -> EnterResult<()> {
    let _rg = RawGuard::new();
    let max_idx = all_questions.len();
    let mut is_all_pass = all_questions
        .iter()
        .map(|question| match &question.enter_require {
            Typing(typ_detial) => (typ_detial.require)(&question.curr_input),
            MultipleChoice(_) => !question.curr_input.is_empty(),
        })
        .collect::<Vec<bool>>();
    let mut curr_idx = 0;
    let mut err_messagesc = "";
    let finish_h = (max_idx + 1) * 2;
    loop {
        let _ = terminal::enable_raw_mode();
        let mut full_text_of_hints = "\x1b[?1049h\x1b[?25l\x1b[2J\x1b[?7l".to_string();
        all_questions
            .iter()
            .enumerate()
            .for_each(|(idx, question)| {
                let h = (idx + 1) * 2;
                let hint = &question.hint;
                let user_input = &question.curr_input;
                full_text_of_hints.push_str(&format!(
                    "\x1b[{h};1H\x1b[{}m{}. {hint}{}\x1b[0m\x1b[7h",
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
                    if curr_idx == max_idx && !is_all_pass.iter().any(|c| !c) {
                        println!("\x1b[?1049l");
                        return OkEnter(());
                    } else if curr_idx == max_idx {
                        continue;
                    }
                    let ans = all_questions[curr_idx].get_input(
                        (curr_idx + 1) as u16 * 2,
                        all_questions[curr_idx].hint.width() as u16 + 2,
                    );
                    match ans {
                        OkEnter(_) => {
                            is_all_pass[curr_idx] = true;
                            err_messagesc = "";
                        }
                        InvalidEnter => {
                            if let Typing(typ) = &all_questions[curr_idx].enter_require {
                                err_messagesc = typ.wrong_input_show_this;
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
