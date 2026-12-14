use crate::box_case::BoxCaseOutfit;
use crate::get_input::EnterResult::OkEnter;
use crate::get_input::{EnterResult, RawGuard, get_key};
use crossterm::event::{KeyCode, KeyEventKind};
use crossterm::terminal;
use std::fmt::Write as _;
use std::io::{Write, stdout};
use unicode_width::UnicodeWidthStr;
pub struct MenuOutfit<'a> {
    pub title: String,
    pub box_case: BoxCaseOutfit<'a>,
    pub case_color: u8,
    pub highlight_color: u8,
    pub text_color: u8,
    pub text_case_color: u8,
    pub max_choices_per_page: u16,
    pub min_width: u16,
    pub quit_key: KeyCode,
    pub cursor: &'a str,
}
impl Default for MenuOutfit<'_> {
    fn default() -> Self {
        Self {
            title: "".to_string(),
            box_case: BoxCaseOutfit::default(),
            case_color: 39,
            highlight_color: 7,
            text_color: 39,
            text_case_color: 49,
            max_choices_per_page: 6,
            min_width: 10,
            quit_key: KeyCode::Esc,
            cursor: "⏵",
        }
    }
}
impl<'a> MenuOutfit<'a> {
    pub fn new(
        title: String,
        box_case: BoxCaseOutfit<'a>,
        case_color: u8,
        highlight_color: u8,
        text_color: u8,
        text_case_color: u8,
        max_choices_per_page: u16,
        min_width: u16,
        quit_key: KeyCode,
        cursor: &'a str,
    ) -> Self {
        MenuOutfit {
            title,
            case_color,
            box_case,
            highlight_color,
            text_color,
            text_case_color,
            max_choices_per_page,
            min_width,
            quit_key,
            cursor,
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
        h: u16,
        c: u16,
        options: &[&str],
        curr_index: usize,
        curr_page: usize,
        total_page: usize,
        width: usize,
    ) {
        let width_for_highlight = width + 1;
        let width_add_gap = width + 3;
        let mut full_text = String::with_capacity(1500);
        //------ ------------ ------- ------------ ------------ ------------ ----------
        let next_line = format!("\r\n\x1b[{c}C");
        let top = &format!(
            "\x1b[{h}H\x1b[{c}C{}{next_line}\
            \x1b[{}m{next_line}\
            {}{}{}\x1b[0m{next_line}",
            self.title,
            self.case_color,
            self.box_case.box_top_left,
            self.add_padding_to_text(" (⏴a|d⏵) ", width_add_gap, self.box_case.box_hor),
            self.box_case.box_top_right,
        );
        let bottom = &format!(
            "\x1b[{}m{}{}{}\x1b[0m{next_line}",
            self.case_color,
            self.box_case.box_bottom_left,
            self.add_padding_to_text(
                &format!(" (p.{curr_page}/{total_page}) "),
                width_add_gap,
                self.box_case.box_hor,
            ),
            self.box_case.box_bottom_right,
        );
        let middle = &format!(
            "\x1b[{}m{vec}{}{vec}\x1b[0m{next_line}",
            self.case_color,
            " ".repeat(width_add_gap),
            vec = self.box_case.box_vec,
        );
        //------ ------------ ------- ------------ ------------ ------------ ----------
        full_text.push_str(&format!("{}{}", top, middle));
        options.iter().enumerate().for_each(|(idx,choice)| {
            let _ = write!(
                full_text,
                "\x1b[{c}m{vec} \x1b[0m\x1b[{t}m\x1b[{h}m{}\x1b[0m\x1b[{c}m {vec}\x1b[0m{next_line}{middle}",
                self.add_padding_to_text(
                    &format!("{}{}", if curr_index == idx { self.cursor } else { "" }, choice),
                    width_for_highlight,
                    " "
                ),
                c = self.case_color,
                h = if curr_index == idx {
                    self.highlight_color
                } else {
                    self.text_case_color
                },
                t = self.text_color,
                vec = self.box_case.box_vec,
            );
        });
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
pub fn menu(menu_outfit: &MenuOutfit, options: &[&str], h: u16, c: u16) -> EnterResult<String> {
    let _rg = RawGuard::new();
    let _ = terminal::enable_raw_mode();
    let mut width = options.iter().map(|o| o.width()).max().expect(
            "\r\x1b[31mErr: cant read the options.\nPlease check is there anything options in the array that u just provide!\x1b[0m"
        );
    if width < menu_outfit.min_width as usize {
        width = menu_outfit.min_width as usize;
    }
    let mut curr_index = 0;
    let mut curr_page = 0;
    let pages: Vec<&[&str]> = options
        .chunks((menu_outfit.max_choices_per_page as usize).max(1))
        .collect();
    let total_page = pages.len() - 1;
    //------ ------------ ------- ------------ ------------ ------------ ----------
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
        match get_key() {
            Some(key) if key.kind != KeyEventKind::Release => match key.code {
                a if a == menu_outfit.quit_key => return EnterResult::Quit,
                KeyCode::Enter => {
                    return OkEnter(pages[curr_page][curr_index].to_string());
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
