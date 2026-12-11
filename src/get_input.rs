pub struct Picture<'a> {
    png_base64: &'a str,
    h: u8,
    c: u8,
}
impl<'a> Picture<'a> {
    pub fn new(png_base64: &'a str, h: u8, c: u8) -> Self {
        Picture { png_base64, h, c }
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
            println!(
                "\x1b[{};{}H\x1b_Ga=T,f=100,c=20,r=43,m=0;{first}\x1b\\",
                self.h, self.c
            );
            return;
        };
        let _ = write!(
            full_message,
            "\x1b[{};{}H\x1b_Ga=T,f=100,c=10,m=1;{first}\x1b\\",
            self.h, self.c
        );
        cat_list_4kb.iter().for_each(|cat| {
            let _ = write!(full_message, "\x1b_Gm=1;{cat}\x1b\\");
        });
        let _ = write!(full_message, "\x1b_Gm=0;{end}\x1b\\");
        println!("{full_message}");
    }
}
use crate::menu::{MenuOutFit, menu};
use crossterm::{
    self,
    event::{self, Event, KeyCode, KeyEvent},
    terminal,
};
use std::fmt::Write as _;
use std::{
    collections::VecDeque,
    io::{Write, stdin, stdout},
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr as _};
pub struct RawGuard;
impl RawGuard {
    pub fn new() -> Self {
        terminal::enable_raw_mode().expect("\x1b[31mErr : cant able to open RAW MODE\x1b[0m");
        RawGuard
    }
}
impl Drop for RawGuard {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}
pub struct TextBarOutfit<'a> {
    pub cursor: char,
    pub text_color: u8,
    pub bar_color: u8,
    pub bar_length: u8,
    pub quit_key: KeyCode,
    raw_guard: &'a RawGuard,
}
impl<'a> TextBarOutfit<'a> {
    pub fn default(raw_guard: &'a RawGuard) -> Self {
        TextBarOutfit {
            cursor: '|',
            text_color: 0,
            bar_color: 100,
            bar_length: 30,
            quit_key: KeyCode::Esc,
            raw_guard,
        }
    }
    pub fn new(
        cursor: char,
        text_color: u8,
        bar_color: u8,
        bar_length: u8,
        quit_key: KeyCode,
        raw_guard: &'a RawGuard,
    ) -> Self {
        let this_bar_length = bar_length.max(3);
        TextBarOutfit {
            cursor,
            text_color,
            bar_color,
            bar_length: this_bar_length,
            quit_key,
            raw_guard,
        }
    }
    fn add_padding_to_text(&self, curr_text: Option<&str>) -> String {
        let Some(text) = curr_text else {
            return " ".repeat(self.bar_length as usize).to_string();
        };
        let actual_len_of_the_text = text.width() + self.cursor.width().unwrap_or(0);
        let total_space = if (self.bar_length as usize)
            .checked_sub(actual_len_of_the_text)
            .is_some()
        {
            (self.bar_length as usize) - actual_len_of_the_text
        } else {
            0
        };
        let mut result: String = text.to_string();
        result.push_str(&" ".repeat(total_space));
        result
    }
    fn get_range_text_leader(&self, full_message: &[char], curr_index: usize) -> Option<String> {
        if full_message.is_empty() {
            return None;
        }
        let self_cursor_len = self.cursor.width().unwrap_or(0);
        let all_char_len = full_message
            .iter()
            .filter_map(|c| c.width())
            .collect::<Vec<usize>>();
        // Not over the bar
        if all_char_len.iter().sum::<usize>() + self_cursor_len < self.bar_length as usize {
            return Some(self.get_range_text_when_fitable(full_message, curr_index));
        }
        // Over the bar but in head
        let start_to_curr_index_length = all_char_len
            .get(0..curr_index)
            .map(|lengths| lengths.iter().sum::<usize>() + self_cursor_len)
            .unwrap_or(self_cursor_len);
        if start_to_curr_index_length <= self.bar_length as usize {
            return self.get_range_texet_when_not_fitable_in_head(
                full_message,
                curr_index,
                start_to_curr_index_length,
                &all_char_len,
            );
        }
        // Over the bar and curr out of bar already
        Some(
            self.get_range_text_out_when_not_fitable(
                full_message,
                curr_index,
                &all_char_len,
                self_cursor_len,
            )
            .unwrap_or("UWU".to_string()),
        )
    }
    fn get_range_text_out_when_not_fitable(
        &self,
        full_message: &[char],
        curr_index: usize,
        all_char_len: &[usize],
        self_cursor_len: usize,
    ) -> Option<String> {
        let mut end_idx = curr_index - 1;
        let mut next_idx = curr_index - 2;
        let Some(mut curr_len) = all_char_len
            .get(curr_index - 1)
            .map(|&c| c + self_cursor_len)
        else {
            return None;
        };
        while next_idx != 0 && curr_len < (self.bar_length as usize) {
            if let Some(next_len) = all_char_len.get(next_idx) {
                curr_len += next_len;
                end_idx = next_idx;
            } else {
                break;
            }
            next_idx -= 1;
        }
        let result = full_message
            .get(end_idx..curr_index)
            .map(|chars| chars.iter().map(|c| c.to_string()).collect::<Vec<String>>())
            .map(|chars_str| chars_str.join(""))
            .map(|str| format!("{}{}", str, self.cursor));
        result
    }
    fn get_range_texet_when_not_fitable_in_head(
        &self,
        full_message: &[char],
        curr_index: usize,
        start_to_curr_index_length: usize,
        all_char_len: &[usize],
    ) -> Option<String> {
        let mut end_idx = curr_index;
        let mut curr_length = start_to_curr_index_length;
        loop {
            if curr_length as u8 >= self.bar_length {
                break;
            }
            let next_char_length = all_char_len.get(end_idx);
            if next_char_length.is_some_and(|&length| {
                curr_length += length;
                curr_length <= (self.bar_length as usize)
            }) {
                end_idx += 1;
            } else {
                break;
            }
        }
        let Some(mut result) = full_message
            .get(0..end_idx)
            .map(|chars| chars.iter().map(|c| c.to_string()).collect::<Vec<String>>())
        else {
            return None;
        };
        result.insert(curr_index, self.cursor.to_string());
        return Some(result.join(""));
    }
    fn get_range_text_when_fitable(&self, full_message: &[char], curr_index: usize) -> String {
        let message_vec = full_message
            .iter()
            .map(|c| c.to_string())
            .collect::<Vec<String>>();
        let message = format!(
            "{}{}{}",
            message_vec[0..curr_index].join(""),
            self.cursor,
            message_vec[curr_index..full_message.len()].join("")
        );
        return message;
    }
}
pub fn get_input_text_bar(
    text_outfit: &TextBarOutfit,
    h: u8,
    c: u8,
    curr_message: Option<&str>,
) -> Option<String> {
    let mut full_message: Vec<char> = if let Some(text) = curr_message {
        text.to_string().chars().collect()
    } else {
        vec![]
    };
    let mut curr_index = full_message.len();
    loop {
        let full_message_that_able_to_see =
            text_outfit.get_range_text_leader(&full_message, curr_index);
        println!(
            "\x1b[?25l\x1b[{h};{c}H\x1b[{}m\x1b[{}m{}\x1b[0m",
            text_outfit.text_color,
            text_outfit.bar_color,
            text_outfit.add_padding_to_text(full_message_that_able_to_see.as_deref()),
        );
        match get_key(text_outfit.raw_guard) {
            Some(key) if !KeyEvent::is_release(&key) => {
                if key.code == text_outfit.quit_key {
                    let _ = terminal::disable_raw_mode();
                    println!("\x1b[?25h");
                    return None;
                };
                if key.code == KeyCode::Enter {
                    let _ = terminal::disable_raw_mode();
                    println!("\x1b[?25h");
                    return Some(full_message.iter().collect());
                }
                if let KeyCode::Char(k) = key.code {
                    full_message.insert(curr_index, k);
                    curr_index += 1;
                    continue;
                }
                if key.code == KeyCode::Delete || key.code == KeyCode::Backspace {
                    if curr_index != 0 {
                        full_message.remove(curr_index - 1);
                        curr_index -= 1;
                    }
                }
                if key.code == KeyCode::Left {
                    if curr_index != 0 {
                        curr_index -= 1;
                    }
                    continue;
                }
                if key.code == KeyCode::Right {
                    if curr_index != full_message.len() {
                        curr_index += 1;
                    }
                    continue;
                }
            }
            _ => continue,
        }
    }
}

pub fn get_key(_rg: &RawGuard) -> Option<event::KeyEvent> {
    let Ok(Event::Key(input)) = event::read() else {
        return None;
    };
    Some(input)
}
pub fn get_input(hint: &str) -> Option<String> {
    print!("{}", hint);
    stdout().flush().unwrap();
    let mut s = String::new();
    stdin()
        .read_line(&mut s)
        .expect("\x1b[31mErr: Something get wrong when try to get the input\x1b[0m");
    if s.trim().is_empty() {
        return None;
    }
    Some(s)
}

pub struct MultipleChoiceDetial<'a> {
    menu_outfit: &'a MenuOutFit<'a>,
    choices: &'a [&'a str],
}
pub enum EnterRequire<'a> {
    Typing(&'a TextBarOutfit<'a>),
    MultipleChoice(MultipleChoiceDetial<'a>),
}
impl<'a> EnterRequire<'a> {
    pub fn new_typing(textbar_outfit: &'a TextBarOutfit) -> Self {
        EnterRequire::Typing(textbar_outfit)
    }
    pub fn new_menu(menu_outfit: &'a MenuOutFit, choices: &'a [&'a str]) -> Self {
        EnterRequire::MultipleChoice(MultipleChoiceDetial {
            menu_outfit,
            choices,
        })
    }
}
pub struct QuestionDetail<'a> {
    _raw_guard: &'a RawGuard,
    pub enter_require: EnterRequire<'a>,
    pub hint: String,
    user_input: Option<String>,
}
impl<'a> QuestionDetail<'a> {
    pub fn new(rg: &'a RawGuard, enter_require: EnterRequire<'a>, hint: String) -> Self {
        QuestionDetail {
            _raw_guard: rg,
            enter_require,
            hint,
            user_input: None,
        }
    }
    fn get_typing(&self, textbar_outfit: &TextBarOutfit, h: u8, c: u8) -> Option<String> {
        let middle_length = textbar_outfit.bar_length as usize + 2;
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
        get_input_text_bar(textbar_outfit, h + 1, c + 2, self.user_input.as_deref())
    }
    fn get_mc(mc_data: &MultipleChoiceDetial, h: u8, c: u8) -> Option<String> {
        menu(mc_data.menu_outfit, mc_data.choices, h, c)
    }
    pub fn get_input(&mut self, h: u8, c: u8) -> Option<&str> {
        let result = match &self.enter_require {
            EnterRequire::Typing(a) => self.get_typing(a, h, c),
            EnterRequire::MultipleChoice(a) => Self::get_mc(a, h, c),
        };
        self.user_input = result;
        self.user_input.as_deref()
    }
}
fn get_multiple_input_base<F: Fn()>(
    show_img: F,
    all_questions: &mut [QuestionDetail],
    quit_key: KeyCode,
) -> bool {
    let rg = RawGuard::new();
    let max_idx = all_questions.len();
    let mut is_all_ented = vec![false; max_idx];
    let mut curr_idx = 0;
    loop {
        let _ = terminal::enable_raw_mode();
        let mut full_text_of_hints = "\x1b[?1049h\x1b[1J\x1b[?7l".to_string();
        all_questions
            .iter()
            .enumerate()
            .for_each(|(idx, question)| {
                let h = (idx + 1) * 2;
                let hint = &question.hint;
                let user_input = question.user_input.as_deref().unwrap_or("");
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
        println!("{full_text_of_hints}");
        show_img();
        match get_key(&rg) {
            Some(a) if !a.is_release() => match a.code {
                key if key == quit_key => {
                    println!("\x1b[?1049l");
                    return false;
                }
                key if key == KeyCode::Enter => {
                    if curr_idx == max_idx && !is_all_ented.iter().any(|c| !c) {
                        println!("\x1b[?1049l");
                        return true;
                    } else if curr_idx == max_idx {
                        continue;
                    }
                    if all_questions[curr_idx]
                        .get_input(
                            curr_idx as u8 * 2 + 1,
                            all_questions[curr_idx].hint.width() as u8,
                        )
                        .is_some_and(|c| !c.is_empty())
                    {
                        is_all_ented[curr_idx] = true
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
pub fn get_multiple_input(all_questions: &mut [QuestionDetail], quit_key: KeyCode) -> bool {
    get_multiple_input_base(|| (), all_questions, quit_key)
}
pub fn get_multiple_input_picture(
    picture: &Picture,
    all_questions: &mut [QuestionDetail],
    quit_key: KeyCode,
) -> bool {
    get_multiple_input_base(|| picture.show_img(), all_questions, quit_key)
}
