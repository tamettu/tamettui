use crate::get_input::{RawGuard, get_key};
use crossterm::event::{KeyCode, KeyEventKind};
use crossterm::terminal;
use std::fmt::Write as _;
use std::io::{Write, stdout};
use unicode_width::UnicodeWidthStr;
pub struct MenuOutFit<'a> {
    _raw_guard: &'a RawGuard,
    pub title: String,
    pub case_color: u8,
    pub highlight_color: u8,
    pub text_color: u8,
    pub text_case_color: u8,
    pub max_choices_per_page: u8,
    pub min_width: u8,
    pub quit_key: KeyCode,
}
impl<'a> MenuOutFit<'a> {
    pub fn default(raw_guard: &'a RawGuard) -> Self {
        Self {
            _raw_guard: raw_guard,
            title: "uwu Menu uwu".to_string(),
            case_color: 33,
            highlight_color: 45,
            text_color: 30,
            text_case_color: 46,
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
        }
    }
    pub fn new(
        raw_guard: &'a RawGuard,
        title: String,
        case_color: u8,
        highlight_color: u8,
        text_color: u8,
        text_case_color: u8,
        max_choices_per_page: u8,
        min_width: u8,
        quit_key: KeyCode,
    ) -> Self {
        MenuOutFit {
            _raw_guard: raw_guard,
            title,
            case_color,
            highlight_color,
            text_color,
            text_case_color,
            max_choices_per_page,
            min_width,
            quit_key,
        }
    }
    fn add_padding_to_text(&self, text: &str, max_width: usize, pad_text: &str) -> String {
        let actual_len_of_the_text = text.width();
        let total_space = max_width.saturating_sub(actual_len_of_the_text);
        let left_pad = total_space / 2;
        let right_pad = total_space.saturating_sub(left_pad);
        format!(
            "{}{}{}",
            pad_text.repeat(left_pad),
            text,
            pad_text.repeat(right_pad)
        )
    }
    fn show_menu_map(
        &self,
        h: u8,
        c: u8,
        options: &[&str],
        curr_index: usize,
        curr_page: usize,
        total_page: usize,
        width: usize,
    ) {
        let width_for_highlight = width + 1;
        let wdith_add_gap = width + 3;
        let mut full_text = String::with_capacity(1500);
        //------ ------------ ------- ------------ ------------ ------------ ----------
        let next_line = format!("\r\n\x1b[{c}C");
        let top = &format!(
            "\x1b[{h}H\x1b[{c}C{}{next_line}\x1b[{}m{next_line}╭{}╮\x1b[0m{next_line}",
            self.title,
            self.case_color,
            self.add_padding_to_text(" (⏴a|d⏵) ", wdith_add_gap, "─"),
        );
        let bottom = &format!(
            "\x1b[{}m╰{}╯\x1b[0m{next_line}",
            self.case_color,
            self.add_padding_to_text(
                &format!(" (p.{curr_page}/{total_page}) "),
                wdith_add_gap,
                "─"
            ),
        );
        let middle = &format!(
            "\x1b[{}m│{}│\x1b[0m{next_line}",
            self.case_color,
            " ".repeat(wdith_add_gap)
        );
        //------ ------------ ------- ------------ ------------ ------------ ----------
        full_text.push_str(&format!("{}{}", top, middle));
        for (i, o) in options.iter().enumerate() {
            let _ = write!(
                full_text,
                "\x1b[{c}m│ \x1b[0m\x1b[{t}m\x1b[{h}m{}\x1b[0m\x1b[{c}m │\x1b[0m{next_line}{middle}",
                self.add_padding_to_text(
                    &format!("{}{}", if curr_index == i { "❥" } else { "" }, o),
                    width_for_highlight,
                    " "
                ),
                c = self.case_color,
                h = if curr_index == i {
                    self.highlight_color
                } else {
                    self.text_case_color
                },
                t = self.text_color,
            );
            continue;
        }
        //------ ------------ ------- ------------ ------------ ------------ ----------
        if self.max_choices_per_page as usize > options.len() {
            for _ in (options.len())..self.max_choices_per_page as usize {
                let _ = write!(full_text, "{}", middle);
                let _ = write!(full_text, "{}", middle);
            }
        }
        //------ ------------ ------- ------------ ------------ ------------ ----------
        full_text.push_str(bottom);
        print!("{full_text}");
        let _ = stdout().flush();
    }
}
pub fn menu(menu_outfit: &MenuOutFit, options: &[&str], h: u8, c: u8) -> Option<String> {
    let mut width = options.iter().map(|o| o.width()).max().expect(
            "\r\x1b[31mErr: cant read the options.\nPlease check is there anything options in the array that u just provide!\x1b[0m"
        );
    if width < menu_outfit.min_width as usize {
        width = menu_outfit.min_width as usize;
    }
    let mut curr_index = 0;
    let mut curr_page = 0;
    if options.is_empty() {
        panic!(
            "\x1b[31mCan't handle empty list\nplease input a array that have cell inside.\x1b[0m"
        );
    }
    let pages: Vec<&[&str]> = options
        .chunks(menu_outfit.max_choices_per_page as usize)
        .collect();
    let total_page = pages.len() - 1;
    //------ ------------ ------- ------------ ------------ ------------ ----------
    let _ = terminal::enable_raw_mode();
    loop {
        menu_outfit.show_menu_map(
            h,
            c,
            pages[curr_page],
            curr_index,
            curr_page,
            total_page,
            width,
        );
        //------ ------------ ------- ------------ ------------ ------------ ----------
        match get_key(menu_outfit._raw_guard) {
            Some(key) if key.kind != KeyEventKind::Release => match key.code {
                a if a == menu_outfit.quit_key => return None,
                KeyCode::Enter => {
                    return Some(pages[curr_page][curr_index].to_string());
                }
                k if k == KeyCode::Char('w') || k == KeyCode::Up => {
                    curr_index = if curr_index == 0 {
                        pages[curr_page].len() - 1
                    } else {
                        curr_index - 1
                    };
                }
                k if k == KeyCode::Char('s') || k == KeyCode::Down => {
                    curr_index = if curr_index == pages[curr_page].len() - 1 {
                        0
                    } else {
                        curr_index + 1
                    };
                }
                k if k == KeyCode::Char('a') || k == KeyCode::Left => {
                    curr_page = if curr_page == 0 {
                        total_page
                    } else {
                        curr_page - 1
                    };
                    curr_index = 0;
                }
                k if k == KeyCode::Char('d') || k == KeyCode::Right => {
                    curr_page = if curr_page == total_page {
                        0
                    } else {
                        curr_page + 1
                    };
                    curr_index = 0;
                }
                _ => continue,
            },
            _ => continue,
        };
        //------ ------------ ------- ------------ ------------ ------------ ----------
    }
}
