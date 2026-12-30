use crate::{
    EnterResult::{self, OkEnter},
    Guard, RawGuard,
    box_case::BoxCaseOutfit,
    check_environment,
    color::Color::{self, Ansi},
    get_input::InputMode::{ContinuousInput, SingleInput},
    print_flush,
};
use crossterm::{
    self,
    event::{self, Event, KeyCode, KeyEvent},
    terminal::{self, enable_raw_mode},
};
use std::io::{Write, stdin, stdout};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr as _};
enum InputMode {
    SingleInput,
    ContinuousInput,
}
/// Defines the text bar look for [`get_input_text_bar`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TextBarOutfit<'a> {
    /// cursor character of the text bar
    pub cursor: char,
    /// color of the text
    pub text_color: Color,
    /// color of the text bar
    pub bar_color: Color,
    /// length of the text bar
    pub bar_length: u16,
    /// quit key of the [`get_input_text_bar`]
    pub quit_key: KeyCode,
    /// case of the text bar (use `None` for no border)
    pub bar_case: Option<BoxCaseOutfit<'a>>,
    /// color of the [`bar_case`]
    pub bar_case_color: Color,
}
impl Default for TextBarOutfit<'_> {
    fn default() -> Self {
        TextBarOutfit {
            cursor: '|',
            text_color: Ansi(0),
            bar_color: Ansi(100),
            bar_length: 30,
            quit_key: KeyCode::Esc,
            bar_case: None,
            bar_case_color: Ansi(39),
        }
    }
}
impl<'a> TextBarOutfit<'a> {
    pub fn new(
        cursor: char,
        text_color: Color,
        bar_color: Color,
        bar_length: u16,
        quit_key: KeyCode,
        bar_case: Option<BoxCaseOutfit<'a>>,
        bar_case_color: Color,
    ) -> Self {
        TextBarOutfit {
            cursor,
            text_color,
            bar_color,
            bar_length,
            quit_key,
            bar_case,
            bar_case_color,
        }
    }
    chain_creator! {
        cursor: char,
        text_color: Color,
        bar_color: Color,
        bar_length: u16,
        quit_key: KeyCode,
        bar_case_color: Color,
    }
    pub fn bar_case(mut self, box_case: BoxCaseOutfit<'a>) -> Self {
        self.bar_case = Some(box_case);
        self
    }
    fn add_padding_to_text(&self, curr_text: Option<&str>) -> String {
        let max_width = self.bar_length.max(3) as usize;
        let Some(text) = curr_text else {
            return " ".repeat(self.bar_length as usize).to_string();
        };
        let actual_len_of_the_text = text.width() + self.cursor.width().unwrap_or(0);
        let total_space = max_width.saturating_sub(actual_len_of_the_text);
        let mut result: String = text.to_string();
        result.push_str(&" ".repeat(total_space));
        result
    }
    fn get_range_text_leader(&self, full_message: &[char], curr_index: usize) -> Option<String> {
        let max_width = self.bar_length.max(3) as usize;
        if full_message.is_empty() {
            return None;
        }
        let self_cursor_len = self.cursor.width().unwrap_or(0);
        let all_char_len = full_message
            .iter()
            .filter_map(|c| c.width())
            .collect::<Vec<usize>>();
        // Not over the bar
        if all_char_len.iter().sum::<usize>() + self_cursor_len < max_width {
            return Some(self.get_range_text_when_fitable(full_message, curr_index));
        }
        // Over the bar but in head
        let start_to_curr_index_length = all_char_len
            .get(0..curr_index)
            .map(|lengths| lengths.iter().sum::<usize>() + self_cursor_len)
            .unwrap_or(self_cursor_len);
        if start_to_curr_index_length <= max_width {
            return self.get_range_text_when_not_fitable_in_head(
                full_message,
                curr_index,
                start_to_curr_index_length,
                &all_char_len,
                max_width,
            );
        }
        // Over the bar and curr out of bar already
        self.get_range_text_out_when_not_fitable(
            full_message,
            curr_index,
            &all_char_len,
            self_cursor_len,
            max_width,
        )
    }
    fn get_range_text_out_when_not_fitable(
        &self,
        full_message: &[char],
        curr_index: usize,
        all_char_len: &[usize],
        self_cursor_len: usize,
        max_width: usize,
    ) -> Option<String> {
        let mut end_idx = curr_index - 1;
        let mut next_idx = curr_index - 2;
        let Some(mut curr_len) = all_char_len
            .get(curr_index - 1)
            .map(|&c| c + self_cursor_len)
        else {
            return None;
        };
        while next_idx != 0 && curr_len < (max_width as usize) {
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
    fn get_range_text_when_not_fitable_in_head(
        &self,
        full_message: &[char],
        curr_index: usize,
        start_to_curr_index_length: usize,
        all_char_len: &[usize],
        max_width: usize,
    ) -> Option<String> {
        let mut end_idx = curr_index;
        let mut curr_length = start_to_curr_index_length;
        loop {
            if curr_length >= max_width {
                break;
            }
            let next_char_length = all_char_len.get(end_idx);
            if next_char_length.is_some_and(|&length| {
                curr_length += length;
                curr_length <= (max_width)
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
fn get_input_text_bar_base(
    input_mode: InputMode,
    text_outfit: TextBarOutfit,
    bar_h: u16,
    bar_c: u16,
    curr_message: Option<&str>,
) -> EnterResult<String> {
    check_environment();
    let _rg = RawGuard::new();
    let _hide_cursor_guard = Guard::new(|| {
        print_flush("\x1b[?25h");
    });
    print_flush("\x1b[?25l");
    let _ = enable_raw_mode();
    let (h, c) = if let Some(bar_case) = &text_outfit.bar_case {
        let h = bar_h.saturating_sub(1);
        let middle_length = text_outfit.bar_length as usize + 2;
        let next_line = format!("\r\n\x1b[{bar_c}G");
        println!(
            "\x1b[{h};{bar_c}H\x1b[{}m\
            {}{hor}{}{next_line}\
            {vec}\x1b[{middle_length}C{vec}{next_line}\
            {}{hor}{}\x1b[0m",
            text_outfit.bar_case_color,
            bar_case.box_top_left,
            bar_case.box_top_right,
            bar_case.box_bottom_left,
            bar_case.box_bottom_right,
            vec = bar_case.box_vec,
            hor = bar_case.box_hor.repeat(middle_length)
        );
        (bar_h, bar_c + 2)
    } else {
        (bar_h, bar_c)
    };
    let mut full_message: Vec<char> = curr_message.map(|c| c.chars().collect()).unwrap_or(vec![]);
    let mut curr_index = full_message.len();
    loop {
        let full_message_that_able_to_see =
            text_outfit.get_range_text_leader(&full_message, curr_index);
        print!(
            "\x1b[?25l\x1b[{h};{c}H\x1b[{}m\x1b[{}m{}\x1b[0m",
            text_outfit.text_color,
            text_outfit.bar_color,
            text_outfit.add_padding_to_text(full_message_that_able_to_see.as_deref()),
        );
        let _ = stdout().flush();
        match get_key() {
            Some(key) if !KeyEvent::is_release(&key) => {
                if key.code == text_outfit.quit_key {
                    return EnterResult::Quit;
                };
                if key.code == KeyCode::Enter {
                    return OkEnter(full_message.iter().collect());
                }
                if let KeyCode::Char(k) = key.code {
                    full_message.insert(curr_index, k);
                    match input_mode {
                        SingleInput => {
                            return OkEnter(full_message.iter().collect());
                        }
                        ContinuousInput => {
                            curr_index += 1;
                            continue;
                        }
                    }
                }
                if key.code == KeyCode::Delete || key.code == KeyCode::Backspace {
                    if curr_index != 0 {
                        full_message.remove(curr_index - 1);
                        curr_index -= 1;
                    }
                    if let SingleInput = input_mode {
                        return OkEnter(full_message.iter().collect());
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
/// Shows a fixed size text bar for typing.
///
/// * Support Left Right key to go left or right
/// * support delete chars middle of the word / sentence
///
/// * h = the y coordinate of the text bar in the terminal
/// * c = the x coordinate of the text bar in the terminal
///
/// # Panics
///
/// Panics if the runtime environment doesn't have `stdin` or `stdout`
pub fn get_input_text_bar(
    text_outfit: TextBarOutfit,
    h: u16,
    c: u16,
    curr_message: Option<&str>,
) -> EnterResult<String> {
    get_input_text_bar_base(ContinuousInput, text_outfit, h, c, curr_message)
}
/// Same as [`get_multiple_text_bar`], but return the message once the user typing a character.
pub fn get_one_input_text_bar(
    text_outfit: TextBarOutfit,
    h: u16,
    c: u16,
    curr_message: Option<&str>,
) -> EnterResult<String> {
    get_input_text_bar_base(SingleInput, text_outfit, h, c, curr_message)
}
/// Gets User key in raw mode
///
/// # Panics
///
/// Panics when the runtime environment is not an interactive terminal.
pub fn get_key() -> Option<event::KeyEvent> {
    check_environment();
    let _rg = if terminal::is_raw_mode_enabled().unwrap_or(false) {
        None
    } else {
        let _ = enable_raw_mode();
        Some(RawGuard::new())
    };
    let Ok(Event::Key(input)) = event::read() else {
        return None;
    };
    Some(input)
}
/// Gets User input like using the method `input` in python but return `Option<String>`
pub fn get_input(hint: &str) -> Option<String> {
    print_flush(&hint);
    stdout().flush().unwrap();
    let mut s = String::new();
    stdin()
        .read_line(&mut s)
        .expect("\x1b[31mFailed to read input\x1b[0m");
    let s_trimed = s.trim();
    if s_trimed.is_empty() {
        return None;
    }
    Some(s_trimed.to_string())
}
