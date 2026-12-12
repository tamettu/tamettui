use crate::get_input::{RawGuard, TextBarOutfit, get_input_text_bar, get_key};
use crate::menu::{MenuOutfit, menu};
use crossterm::event::KeyCode;
use crossterm::terminal;
use std::collections::VecDeque;
use std::fmt::Write as _;
use std::io::{Write, stdout};
use unicode_width::UnicodeWidthStr;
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
struct MultipleChoiceDetail<'a> {
    menu_outfit: &'a MenuOutfit<'a>,
    choices: &'a [&'a str],
}
struct TypingDetail<'a> {
    textbar_outfit: &'a TextBarOutfit<'a>,
    require: fn(&str) -> bool,
}
enum EnterRequire<'a> {
    Typing(TypingDetail<'a>),
    MultipleChoice(MultipleChoiceDetail<'a>),
}
impl<'a> EnterRequire<'a> {
    fn new_typing(textbar_outfit: &'a TextBarOutfit, require: fn(&str) -> bool) -> Self {
        EnterRequire::Typing(TypingDetail {
            textbar_outfit,
            require,
        })
    }
    fn new_menu(menu_outfit: &'a MenuOutfit, choices: &'a [&'a str]) -> Self {
        EnterRequire::MultipleChoice(MultipleChoiceDetail {
            menu_outfit,
            choices,
        })
    }
}
pub struct QuestionDetail<'a> {
    _raw_guard: &'a RawGuard,
    enter_require: EnterRequire<'a>,
    pub hint: &'a str,
    user_input: String,
}
impl<'a> QuestionDetail<'a> {
    pub fn new_typing(
        raw_guard: &'a RawGuard,
        hint: &'a str,
        textbar_outfit: &'a TextBarOutfit,
        require: fn(&str) -> bool,
    ) -> Self {
        let enter_require = EnterRequire::new_typing(textbar_outfit, require);
        QuestionDetail {
            _raw_guard: raw_guard,
            enter_require,
            hint,
            user_input: "".to_string(),
        }
    }
    pub fn new_menu(
        raw_guard: &'a RawGuard,
        hint: &'a str,
        menu_outfit: &'a MenuOutfit,
        choices: &'a [&'a str],
    ) -> Self {
        let enter_require = EnterRequire::new_menu(menu_outfit, choices);
        QuestionDetail {
            _raw_guard: raw_guard,
            enter_require,
            hint,
            user_input: "".to_string(),
        }
    }
    fn get_typing(&self, typing_detial: &TypingDetail, h: u16, c: u16) -> Option<String> {
        let middle_length = typing_detial.textbar_outfit.bar_length as usize + 2;
        let next_line = format!("\r\n\x1b[{c}G");
        let mut box_top = "╭".to_string();
        box_top.push_str(&"─".repeat(middle_length));
        box_top.push('╮');
        let mut box_middle = "│".to_string();
        box_middle.push_str(&" ".repeat(middle_length));
        box_middle.push('│');
        let mut box_bottom = "╰".to_string();
        box_bottom.push_str(&"─".repeat(middle_length));
        box_bottom.push('╯');
        println!("\x1b[{h};{c}H{box_top}{next_line}{box_middle}{next_line}{box_bottom}",);
        get_input_text_bar(
            typing_detial.textbar_outfit,
            h + 1,
            c + 2,
            Some(&self.user_input),
        )
        .filter(|r| (typing_detial.require)(r))
    }
    fn get_mc(mc_data: &MultipleChoiceDetail, h: u16, c: u16) -> Option<String> {
        menu(mc_data.menu_outfit, mc_data.choices, h, c)
    }
    pub fn get_input(&mut self, h: u16, c: u16) -> Option<String> {
        let result = match &self.enter_require {
            EnterRequire::Typing(a) => self.get_typing(a, h, c),
            EnterRequire::MultipleChoice(a) => Self::get_mc(a, h, c),
        };
        if let Some(r) = &result {
            self.user_input = r.to_string();
        } else {
            self.user_input = "".to_string();
        }
        result
    }
}
fn get_multiple_input_base<F: Fn()>(
    show_img: F,
    all_questions: &mut [QuestionDetail],
    quit_key: KeyCode,
) -> Option<Vec<String>> {
    let rg = RawGuard::new();
    let max_idx = all_questions.len();
    let mut all_ans = vec!["".to_string(); max_idx];
    let mut is_all_pass = vec![false; max_idx];
    let mut curr_idx = 0;
    loop {
        let _ = terminal::enable_raw_mode();
        let mut full_text_of_hints = "\x1b[?1049h\x1b[?25l\x1b[1J\x1b[?7l".to_string();
        all_questions
            .iter()
            .enumerate()
            .for_each(|(idx, question)| {
                let h = (idx + 1) * 2;
                let hint = &question.hint;
                let user_input = &question.user_input;
                full_text_of_hints.push_str(&format!(
                    "\x1b[{h};1H\x1b[{}m{hint}{}\x1b[0m\x1b[7h",
                    if curr_idx == idx { 1 } else { 90 },
                    user_input,
                ))
            });
        full_text_of_hints.push_str(&format!(
            "\n\n\r\x1b[{}mFinish\x1b[0m",
            if curr_idx == max_idx { 1 } else { 90 }
        ));
        print!("{full_text_of_hints}");
        show_img();
        let _ = stdout().flush();
        match get_key(&rg) {
            Some(a) if !a.is_release() => match a.code {
                key if key == quit_key => {
                    println!("\x1b[?1049l");
                    return None;
                }
                key if key == KeyCode::Enter => {
                    if curr_idx == max_idx && !is_all_pass.iter().any(|c| !c) {
                        println!("\x1b[?1049l");
                        return Some(all_ans);
                    } else if curr_idx == max_idx {
                        continue;
                    }
                    let ans = all_questions[curr_idx].get_input(
                        curr_idx as u16 * 2 + 1,
                        all_questions[curr_idx].hint.width() as u16,
                    );
                    if let Some(a) = ans {
                        all_ans[curr_idx] = a;
                        is_all_pass[curr_idx] = true;
                    } else {
                        all_ans[curr_idx] = "".to_string();
                        is_all_pass[curr_idx] = false;
                    };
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
    all_questions: &mut [QuestionDetail],
    quit_key: KeyCode,
) -> Option<Vec<String>> {
    get_multiple_input_base(|| (), all_questions, quit_key)
}
pub fn get_multiple_input_picture(
    picture: &Picture,
    all_questions: &mut [QuestionDetail],
    quit_key: KeyCode,
) -> Option<Vec<String>> {
    get_multiple_input_base(|| picture.show_img(), all_questions, quit_key)
}
