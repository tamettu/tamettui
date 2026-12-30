mod mc;
mod multi_select;
mod options_filter;

use crate::box_case::BoxCaseOutfit;
use crate::color::Color::{self, Ansi};
use crate::{TextBarOutfit, print_flush};
use crossterm::event::KeyCode;
pub use mc::*;
pub use multi_select::*;
use options_filter::*;
use std::fmt::Write as _;
use unicode_width::UnicodeWidthStr;
/// Defines the menu look for [`menu`].
///
/// # Examples
///
/// ```no_run
/// use tamettu::{menu, MenuOutfit, OkEnter, Quit, InvalidEnter};
///
/// let menu_outfit = MenuOutfit::default();
/// let options = ["apple","orange","raspberry"];
/// let result = menu(menu_outfit,
///     &options,
///     10,
///     10,
///     "Please select a fruit");
/// match result {
///    OkEnter(opt) => println!("User selected {opt}!"),
///    Quit => println!("User Quit"),
///    InvalidEnter(err_msg) => println!("Error: {err_msg}"),
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct MenuOutfit<'a> {
    /// boundary characters for the menu box
    pub box_case: BoxCaseOutfit<'a>,
    /// color of the [`box_case`]
    pub case_color: Color,
    /// color of the background of the text that is chosen
    pub highlight_color: Color,
    /// color of the text that isn't chosen
    pub text_color: Color,
    /// color of the background of the text
    pub text_case_color: Color,
    /// maximum number of the options per page
    pub max_choices_per_page: u16,
    /// minimum width of the menu
    pub min_width: u16,
    /// exit key of the menu
    pub quit_key: KeyCode,
    /// cursor character of the menu
    pub cursor: &'a str,
}
impl Default for MenuOutfit<'_> {
    /// borning theme, dont use it
    fn default() -> Self {
        Self {
            box_case: BoxCaseOutfit::default(),
            case_color: Ansi(39),
            highlight_color: Ansi(7),
            text_color: Ansi(39),
            text_case_color: Ansi(49),
            max_choices_per_page: 6,
            min_width: 10,
            quit_key: KeyCode::Esc,
            cursor: "⏵",
        }
    }
}
impl<'a> MenuOutfit<'a> {
    pub fn new(
        box_case: BoxCaseOutfit<'a>,
        case_color: Color,
        highlight_color: Color,
        text_color: Color,
        text_case_color: Color,
        max_choices_per_page: u16,
        min_width: u16,
        quit_key: KeyCode,
        cursor: &'a str,
    ) -> Self {
        MenuOutfit {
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
    chain_creator! {
        box_case: BoxCaseOutfit<'a>,
        case_color: Color,
        highlight_color: Color,
        text_color: Color,
        text_case_color: Color,
        max_choices_per_page: u16,
        min_width: u16,
        quit_key: KeyCode,
        cursor: &'a str,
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
    fn show_menu_map<F>(
        &self,
        h: u16,
        c: u16,
        options: &[&str],
        curr_index: usize,
        curr_page: usize,
        total_page: usize,
        width: usize,
        title: &str,
        buf_text: &mut String,
        highlight_condition: F,
    ) where
        F: Fn(usize) -> bool,
    {
        buf_text.clear();
        let width_for_highlight = width + self.cursor.width();
        let width_add_gap = width + self.cursor.width() + 2;
        //------ ------------ ------- ------------ ------------ ------------ ----------
        let next_line = format!("\n\x1b[{c}G");
        let middle = &format!(
            "\x1b[{}m{vec}{}{vec}\x1b[0m{next_line}",
            self.case_color,
            " ".repeat(width_add_gap),
            vec = self.box_case.box_vec,
        );
        let _ = write!(
            buf_text,
            "\x1b[{h};{c}H{}{next_line}\
            \x1b[{}m\
            {}{}{}\x1b[0m{next_line}{middle}",
            title,
            self.case_color,
            self.box_case.box_top_left,
            self.add_padding_to_text(" (⏴a|d⏵) ", width_add_gap, self.box_case.box_hor),
            self.box_case.box_top_right,
        );
        //------ ------------ ------- ------------ ------------ ------------ ----------
        options.iter().enumerate().for_each(|(idx,choice)| {
            let _ = write!(
                buf_text,
                "\x1b[{case_color}m{box_vec} \x1b[0m\x1b[{text_color}m\x1b[{highlight_color}m{}\x1b[0m\x1b[{case_color}m {box_vec}\x1b[0m{next_line}{middle}",
                self.add_padding_to_text(
                    &format!("{}{}", if curr_index == idx { self.cursor } else { "" }, choice),
                    width_for_highlight,
                    " "
                ),
                case_color = self.case_color,
                highlight_color = if highlight_condition(idx) {
                    self.highlight_color
                } else {
                    self.text_case_color
                },
                text_color = self.text_color,
                box_vec = self.box_case.box_vec,
            );
        });
        //------ ------------ ------- ------------ ------------ ------------ ----------
        if self.max_choices_per_page as usize > options.len() {
            for _ in (options.len())..self.max_choices_per_page as usize {
                let _ = write!(buf_text, "{}", middle);
                let _ = write!(buf_text, "{}", middle);
            }
        }
        //------ ------------ ------- ------------ ------------ ------------ ----------
        let _ = write!(
            buf_text,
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
        print_flush(&buf_text);
    }
}
fn move_page_or_idx(
    curr_page: &mut usize,
    curr_index: &mut usize,
    curr_page_len_sub_1: usize,
    total_page_sub_1: usize,
    key_code: KeyCode,
) {
    match key_code {
        k if k == KeyCode::Char('w') || k == KeyCode::Up => {
            *curr_index = if *curr_index == 0 {
                curr_page_len_sub_1
            } else {
                *curr_index - 1
            };
        }
        k if k == KeyCode::Char('s') || k == KeyCode::Down => {
            *curr_index = if *curr_index == curr_page_len_sub_1 {
                0
            } else {
                *curr_index + 1
            };
        }
        k if k == KeyCode::Char('a') || k == KeyCode::Left => {
            *curr_page = if *curr_page == 0 {
                total_page_sub_1
            } else {
                *curr_page - 1
            };
            *curr_index = 0;
        }
        k if k == KeyCode::Char('d') || k == KeyCode::Right => {
            *curr_page = if *curr_page == total_page_sub_1 {
                0
            } else {
                *curr_page + 1
            };
            *curr_index = 0;
        }
        _ => (),
    }
}
