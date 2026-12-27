use crate::EnterResult::OkEnter;
use crate::box_case::BoxCaseOutfit;
use crate::color::Color::{self, Ansi};
use crate::{EnterResult, Guard, RawGuard, check_environment, get_key, print_flush};
use crossterm::event::{KeyCode, KeyEventKind};
use crossterm::terminal;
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
            \x1b[{}m{next_line}\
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
// menu outfit
impl MenuOutfit<'static> {
    /// HI-CHEW Sours Pineapple theme
    pub fn pineapple() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::default(),
            case_color: Color::FrontRgb(255, 209, 102),
            highlight_color: Color::BackgroundRgb(255, 117, 143),
            text_color: Color::FrontRgb(20, 25, 35),
            text_case_color: Color::BackgroundRgb(114, 239, 221),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "❥",
        }
    }
    /// extreme green theme.
    /// kinda like `the matrix` movie theme.
    /// extreme harmful for eyes
    pub fn hacker_green() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::double_lines(),
            case_color: Color::FrontRgb(0, 255, 65),
            highlight_color: Color::Ansi(7),
            text_color: Color::FrontRgb(180, 255, 190),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: ">",
        }
    }
    /// kinda like batman, kinda like black panther. idk, dark purple + punchy yellow
    pub fn batman() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::thick(),
            case_color: Color::FrontRgb(138, 43, 226),
            highlight_color: Color::BackgroundRgb(75, 0, 130),
            text_color: Color::FrontRgb(255, 215, 0),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "᯼ ",
        }
    }
    /// looks like something that businesses love. or the win11 anime girl
    pub fn bank() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::apple_theme_no_glass(),
            case_color: Color::FrontRgb(100, 210, 255),
            highlight_color: Color::BackgroundRgb(59, 130, 246),
            text_color: Color::FrontRgb(245, 247, 250),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "›",
        }
    }
    /// looks like the handsome character `Nanami` from jjk.
    pub fn jjk_fans_husband() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::all_right(),
            case_color: Color::FrontRgb(255, 179, 0),
            highlight_color: Color::BackgroundRgb(46, 125, 50),
            text_color: Color::FrontRgb(255, 224, 130),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "⏵",
        }
    }
    /// cyberpunk neon city with a Monster Ultra Rosá
    pub fn night_city() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::double_lines(),
            case_color: Color::FrontRgb(0, 245, 255),
            highlight_color: Color::BackgroundRgb(255, 0, 127),
            text_color: Color::FrontRgb(245, 250, 255),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "\u{f06d5}",
        }
    }
    /// cyberpsychosis or Yuno Gasai theme idk, just dangerous feeling
    pub fn yuno_gasai() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::double_lines(),
            case_color: Color::FrontRgb(255, 42, 109),
            highlight_color: Color::Ansi(7),
            text_color: Color::FrontRgb(255, 105, 180),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "☣",
        }
    }
    /// McDonald's strawberry milkshake theme
    pub fn sweet_pink() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::default(),
            case_color: Color::FrontRgb(255, 143, 171),
            highlight_color: Color::BackgroundRgb(255, 77, 171),
            text_color: Color::Ansi(1),
            text_case_color: Color::BackgroundRgb(255, 179, 198),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "♡",
        }
    }
    /// yea it basically Mint Chocolate Chip or im color blind
    pub fn mint_chocolate() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::default(),
            case_color: Color::FrontRgb(100, 223, 223),
            highlight_color: Color::BackgroundRgb(128, 255, 219),
            text_color: Color::FrontRgb(25, 35, 35),
            text_case_color: Color::BackgroundRgb(72, 191, 227),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "✿ ",
        }
    }
    /// yea mint_chocolate theme but darker
    pub fn mint_but_darker() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::default(),
            case_color: Color::FrontRgb(114, 239, 221),
            highlight_color: Color::Ansi(7),
            text_color: Color::FrontRgb(128, 255, 219),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "✿",
        }
    }
    /// yeah, soft soft pink blue femboy theme
    pub fn himalayan_salt() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::default(),
            case_color: Color::FrontRgb(255, 158, 197),
            highlight_color: Color::BackgroundRgb(137, 207, 240),
            text_color: Color::FrontRgb(60, 30, 50),
            text_case_color: Color::BackgroundRgb(255, 209, 220),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "🎀",
        }
    }
    /// PIEBERRY PIEBERRY PIEBERRY
    pub fn witchspring_r() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::double_lines(),
            case_color: Color::FrontRgb(255, 143, 171),
            highlight_color: Color::BackgroundRgb(230, 75, 70),
            text_color: Color::FrontRgb(255, 214, 102),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "🥧🍓",
        }
    }
    /// idk, dark yellow case + lighting blue text + dark blue text case
    pub fn forbidden_n_arcanus() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::double_lines(),
            case_color: Color::FrontRgb(255, 214, 10),
            highlight_color: Color::BackgroundRgb(29, 53, 87),
            text_color: Color::FrontRgb(144, 224, 239),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "✨",
        }
    }
    /// Low Cortisol Song theme
    pub fn ocean_simple() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::default(),
            case_color: Color::FrontRgb(72, 149, 239),
            highlight_color: Color::BackgroundRgb(30, 96, 145),
            text_color: Color::FrontRgb(241, 250, 238),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "▶",
        }
    }
    /// My fav one
    pub fn forest() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::all_right(),
            case_color: Color::FrontRgb(82, 183, 136),
            highlight_color: Color::BackgroundRgb(45, 106, 79),
            text_color: Color::FrontRgb(216, 243, 220),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "•",
        }
    }
    /// most user friendly ho ho ho
    pub fn high_contrast() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::thick(),
            case_color: Color::FrontRgb(255, 255, 255),
            highlight_color: Color::Ansi(7),
            text_color: Color::FrontRgb(255, 255, 255),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "➤",
        }
    }
    /// ugly one
    pub fn ork() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::classic(),
            case_color: Color::FrontRgb(212, 163, 115),
            highlight_color: Color::Ansi(7),
            text_color: Color::FrontRgb(250, 237, 205),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: ">",
        }
    }
    /// `tick tock tick tock romeo is on the clock` theme
    pub fn peak_game_theme() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::double_lines(),
            case_color: Color::FrontRgb(212, 175, 55),
            highlight_color: Color::BackgroundRgb(27, 38, 59),
            text_color: Color::FrontRgb(245, 235, 220),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "🗡 ",
        }
    }
    /// peak game peak character theme
    pub fn sophia_butterfly() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::default(),
            case_color: Color::FrontRgb(72, 202, 228),
            highlight_color: Color::Ansi(47),
            text_color: Color::FrontRgb(102, 140, 148),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "🦋",
        }
    }
    /// no lie really exactly cyberpunk 2077 theme
    pub fn cyberpunk_2077() -> Self {
        MenuOutfit {
            box_case: BoxCaseOutfit::thick(),
            case_color: Color::FrontRgb(111, 20, 30),
            highlight_color: Color::Ansi(7),
            text_color: Color::FrontRgb(100, 255, 219),
            text_case_color: Color::BackgroundRgb(6, 7, 8),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: ">",
        }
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
pub fn multi_select(
    menu_outfit: MenuOutfit,
    options: &[&str],
    h: u16,
    c: u16,
    title: &str,
) -> EnterResult<Vec<usize>> {
    check_environment();
    let _rg = RawGuard::new();
    let _ = terminal::enable_raw_mode();
    let _close_7_guard = Guard::new(|| {
        print_flush("\x1b[?7h\x1b[?25h");
    });
    print_flush("\x1b[?7l\x1b[?25l");
    let title = format!("[space]: select | [enter]: confirm\n\x1b[{}G{}", c, title);
    let mut buf_text = String::new();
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
    let mut all_selected: Vec<Vec<bool>> =
        pages.iter().map(|page| vec![false; page.len()]).collect();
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
        //------ ------------ ------- ------------ ------------ ------------ ----------
        match get_key() {
            Some(key) if key.kind != KeyEventKind::Release => match key.code {
                a if a == menu_outfit.quit_key => return EnterResult::Quit,
                KeyCode::Enter => {
                    let mut start_idx = 0;
                    let mut result = Vec::new();
                    for (page_idx, page) in all_selected.iter().enumerate() {
                        result.extend(page.iter().enumerate().filter_map(|(idx, &is_selected)| {
                            is_selected.then_some(idx + start_idx)
                        }));
                        start_idx += pages[page_idx].len();
                    }
                    return OkEnter(result);
                }
                KeyCode::Char(' ') => {
                    println!(
                        "\x1b[2J\r\nYou Selected:\r\n{c}\r\n\
                        Press \x1b[1m[Enter]\x1b[0m to continue\r\n\
                        Press \x1b[1m[{}]\x1b[0m to edit the selection",
                        menu_outfit.quit_key
                    );
                    all_selected[curr_page][curr_index] = !all_selected[curr_page][curr_index]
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
