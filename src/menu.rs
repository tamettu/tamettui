use crate::EnterResult::OkEnter;
use crate::box_case::BoxCaseOutfit;
use crate::color::Color::{self, Ansi};
use crate::{EnterResult, Guard, RawGuard, check_environment, get_key, is_dec_1049h, print_flush};
use crossterm::event::{KeyCode, KeyEventKind};
use crossterm::terminal;
use std::fmt::Write as _;
use std::ops::{Bound, RangeBounds};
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
/// Draws the menu, paginates the options, and allows the user to select an option in raw mode.
///
/// # Panics
///
/// Panics when the runtime environment is not an interactive terminal.
///
/// # Examples
///
/// ```no_run
/// use tamettui::{menu, MenuOutfit, OkEnter, Quit, InvalidEnter};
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
pub fn menu(
    menu_outfit: MenuOutfit,
    options: &[&str],
    h: u16,
    c: u16,
    title: &str,
) -> EnterResult<usize> {
    check_environment();
    let _rg = RawGuard::new();
    let _ = terminal::enable_raw_mode();
    let _close_7_guard = Guard::new(|| {
        print_flush("\x1b[?7h\x1b[?25h");
    });
    print_flush("\x1b[?7l\x1b[?25l");
    let mut buf_text = String::new();
    let max_option_qty_per_page = (menu_outfit.max_choices_per_page as usize)
        .min(options.len())
        .max(1);
    let (_, terminal_height) = terminal::size().unwrap_or((10, 10));
    let h = h
        .min(terminal_height.saturating_sub((max_option_qty_per_page as u16 * 2) + 5))
        .max(1);
    let mut width = options.iter().map(|o| o.width()).max().expect(
            "\r\x1b[31mErr: cant read the options.\nPlease check is there anything options in the array that u just provide!\x1b[0m"
        );
    if width < menu_outfit.min_width as usize {
        width = menu_outfit.min_width as usize;
    }
    let mut curr_index = 0;
    let mut curr_page = 0;
    let pages: Vec<&[&str]> = options.chunks(max_option_qty_per_page).collect();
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
            title,
            &mut buf_text,
            |idx| idx == curr_index,
        );
        //------ ------------ ------- ------------ ------------ ------------ ----------
        match get_key() {
            Some(key) if key.kind != KeyEventKind::Release => match key.code {
                a if a == menu_outfit.quit_key => return EnterResult::Quit,
                KeyCode::Enter => {
                    return OkEnter(
                        pages[..curr_page]
                            .iter()
                            .map(|page| page.len())
                            .sum::<usize>()
                            + curr_index,
                    );
                }
                a => {
                    let temp_cur_page = curr_page;
                    move_page_or_idx(
                        &mut curr_page,
                        &mut curr_index,
                        pages[temp_cur_page].len() - 1,
                        total_page,
                        a,
                    );
                }
            },
            _ => continue,
        };
        //------ ------------ ------- ------------ ------------ ------------ ----------
    }
}
pub fn multi_select<'a, R: RangeBounds<usize> + 'a>(
    menu_outfit: MenuOutfit,
    options: &[&str],
    h: u16,
    c: u16,
    title: &str,
    select_limit: R,
    curr_selected: Option<&[usize]>,
) -> EnterResult<Vec<usize>> {
    check_environment();
    let _rg = RawGuard::new();
    let _ = terminal::enable_raw_mode();
    let _close_layer_guard = if !is_dec_1049h() {
        print_flush("\x1b[?1049h");
        Some(Guard::new(|| print_flush("\x1b[?1049l")))
    } else {
        None
    };
    let _close_7_guard = Guard::new(|| {
        print_flush("\x1b[?7h\x1b[?25h");
    });
    print_flush("\x1b[?7l\x1b[?25l");
    //------ ------------ ------- ------------ ------------ ------------ ----------
    let title = format!("\x1b[2J{}", title);
    let max_option_qty_per_page = (menu_outfit.max_choices_per_page as usize)
        .min(options.len())
        .max(1);
    let (_, terminal_height) = terminal::size().unwrap_or((10, 10));
    let h = h
        .min(terminal_height.saturating_sub((max_option_qty_per_page as u16 * 2) + 5))
        .max(1);
    let mut width = options.iter().map(|o| o.width()).max().expect(
            "\r\x1b[31mErr: cant read the options.\nPlease check is there anything options in the array that u just provide!\x1b[0m"
        );
    if width < menu_outfit.min_width as usize {
        width = menu_outfit.min_width as usize;
    }
    // both Enter and Space is 5 so here compare 5
    let quit_key_len = menu_outfit.quit_key.to_string().len();
    let max_hint_width = quit_key_len.max(5) + 2;
    let next_line = format!("\n\x1b[{c}G");
    let next_line_near_menu = format!("\r\n\x1b[{}G", c + width as u16 + 6);
    let mut buf_text = String::new();
    let range_min = match select_limit.start_bound() {
        Bound::Included(&n) => n,
        Bound::Excluded(&n) => n + 1,
        _ => 0,
    };
    let range_max = match select_limit.end_bound() {
        Bound::Included(&n) => n,
        Bound::Excluded(&n) => n.saturating_sub(1),
        _ => 0,
    };
    let mut total_selcte = 0;
    //------ ------------ ------- ------------ ------------ ------------ ----------
    let mut curr_index = 0;
    let mut curr_page = 0;
    let pages: Vec<&[&str]> = options.chunks(max_option_qty_per_page).collect();
    let total_page = pages.len() - 1;
    let mut all_selected: Vec<Vec<bool>> =
        pages.iter().map(|page| vec![false; page.len()]).collect();
    if let Some(cs) = curr_selected {
        cs.iter().for_each(|&c| {
            all_selected[c / max_option_qty_per_page][c % max_option_qty_per_page] = true;
        });
        total_selcte += cs.len();
    }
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
            &title,
            &mut buf_text,
            |idx| all_selected[curr_page][idx],
        );
        buf_text.clear();
        let is_pass = select_limit.contains(&total_selcte);
        let _ = write!(
            buf_text,
            "\x1b[{};{}H\x1b[K\x1b[{}m[Tab]: hint",
            h + 2,
            c + width as u16 + 6,
            menu_outfit.text_color
        );
        let _ = write!(
            buf_text,
            "\x1b[K{next_line_near_menu}valid range: {}-",
            range_min
        );
        if range_max == 0 {
            let _ = write!(buf_text, "∞");
        } else {
            let _ = write!(buf_text, "{range_max}");
        }
        let _ = write!(
            buf_text,
            "{next_line_near_menu}\x1b[K[Valid]: \x1b[1m\x1b[{}m▐{}\x1b[22m\
            {next_line_near_menu}\x1b[Kselected qty: {}\x1b[0m",
            if is_pass { 32 } else { 31 },
            if is_pass {
                "█████▌"
            } else {
                "▓▒░   "
            },
            total_selcte
        );
        print_flush(&buf_text);
        //------ ------------ ------- ------------ ------------ ------------ ----------
        match get_key() {
            Some(key) if key.kind != KeyEventKind::Release => match key.code {
                a if a == menu_outfit.quit_key => return EnterResult::Quit,
                KeyCode::Enter => {
                    if !select_limit.contains(&total_selcte) {
                        continue;
                    }
                    let mut start_idx = 0;
                    let mut result = Vec::new();
                    for (page_idx, page) in all_selected.iter().enumerate() {
                        result.extend(page.iter().enumerate().filter_map(|(idx, &is_selected)| {
                            is_selected.then_some(idx + start_idx)
                        }));
                        start_idx += pages[page_idx].len();
                    }
                    buf_text.clear();
                    let _ = write!(
                        buf_text,
                        "\x1b[2J\x1b[{}m\x1b[{h};{c}H{next_line}You Selected:",
                        menu_outfit.text_color
                    );
                    let mut start_idx = 0;
                    all_selected
                        .iter()
                        .enumerate()
                        .for_each(|(page_idx, page)| {
                            let old_page_len = buf_text.len();
                            let _ =
                                write!(buf_text, "{next_line}  • Page \x1b[4m{page_idx}\x1b[24m: ");
                            page.iter().enumerate().for_each(|(idx, &is_selected)| {
                                if is_selected {
                                    let _ = write!(
                                        buf_text,
                                        "{next_line}  ├──• {}",
                                        options[start_idx + idx]
                                    );
                                }
                            });
                            start_idx += pages[page_idx].len();
                            if let Some(idx) = buf_text[old_page_len..].rfind('├') {
                                let abs_idx = old_page_len + idx;
                                buf_text.replace_range(abs_idx..abs_idx + '├'.len_utf8(), "└");
                            }
                        });
                    println!(
                        "{}{next_line}Press \x1b[1m[Enter]\x1b[22m to continue\
                        {next_line}Press \x1b[1m[{}]\x1b[22m to edit the selection\x1b[0m",
                        buf_text, menu_outfit.quit_key
                    );
                    loop {
                        match get_key() {
                            Some(k) if !k.kind.is_release() => match k.code {
                                KeyCode::Enter => return OkEnter(result),
                                a if a == menu_outfit.quit_key => break,
                                _ => continue,
                            },
                            _ => continue,
                        }
                    }
                }
                KeyCode::Char(' ') => {
                    let state = &mut all_selected[curr_page][curr_index];
                    *state = !*state;
                    if *state {
                        total_selcte += 1;
                    } else {
                        total_selcte -= 1;
                    }
                }
                KeyCode::Tab => {
                    buf_text.clear();
                    let _ = write!(
                        buf_text,
                        "\x1b[2J\x1b[{h};{c}H\x1b[{}m{:<max_hint_width$}: select\
                        {next_line}[{}]{:<a$}: quit / close hint\
                        {next_line}{:<max_hint_width$}: confirm\
                        {next_line}{:<max_hint_width$}: close hint\x1b[0m",
                        menu_outfit.text_color,
                        "[Space]",
                        menu_outfit.quit_key,
                        "",
                        "[Enter]",
                        "[Tab]",
                        a = max_hint_width - quit_key_len - 2,
                    );
                    print_flush(&buf_text);
                    loop {
                        match get_key() {
                            Some(k) if !k.kind.is_release() => match k.code {
                                KeyCode::Tab => break,
                                KeyCode::Esc => break,
                                _ => continue,
                            },
                            _ => continue,
                        }
                    }
                }
                a => {
                    let temp_cur_page = curr_page;
                    move_page_or_idx(
                        &mut curr_page,
                        &mut curr_index,
                        pages[temp_cur_page].len() - 1,
                        total_page,
                        a,
                    );
                }
            },
            _ => continue,
        };
        //------ ------------ ------- ------------ ------------ ------------ ----------
    }
}
