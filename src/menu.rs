use crate::box_case::BoxCaseOutfit;
use crate::color::Color::{self, Ansi};
use crate::get_input::EnterResult::OkEnter;
use crate::get_input::{EnterResult, RawGuard, get_key};
use crossterm::event::{KeyCode, KeyEventKind};
use crossterm::terminal;
use std::fmt::Write as _;
use std::io::{Write, stdout};
use unicode_width::UnicodeWidthStr;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MenuOutfit<'a> {
    pub title: &'a str,
    pub box_case: BoxCaseOutfit<'a>,
    pub case_color: Color,
    pub highlight_color: Color,
    pub text_color: Color,
    pub text_case_color: Color,
    pub max_choices_per_page: u16,
    pub min_width: u16,
    pub quit_key: KeyCode,
    pub cursor: &'a str,
}
impl Default for MenuOutfit<'_> {
    fn default() -> Self {
        Self {
            title: "",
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
        title: &'a str,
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
        let width_for_highlight = width + self.cursor.width();
        let width_add_gap = width + self.cursor.width() + 2;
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

// menu outfit
impl MenuOutfit<'static> {
    pub fn the_one_you_see_in_demo() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::default(),
            case_color: Color::Ansi(33),
            highlight_color: Color::Ansi(45),
            text_color: Color::Ansi(30),
            text_case_color: Color::Ansi(46),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "❥",
        }
    }
    pub fn hacker_green_blind_your_eyes() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::double_lines(),
            case_color: Color::Ansi(32),
            highlight_color: Color::Ansi(42),
            text_color: Color::Ansi(1),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: ">",
        }
    }

    pub fn idk_kinda_like_badman() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::thick(),
            case_color: Color::Ansi(35),
            highlight_color: Color::Ansi(45),
            text_color: Color::Ansi(33),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "\u{f0241}",
        }
    }

    pub fn simple_macos_or_web_theme() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::apple_theme_no_glass(),
            case_color: Color::Ansi(36),
            highlight_color: Color::Ansi(7),
            text_color: Color::Ansi(39),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "࢈",
        }
    }

    pub fn jurassic_park_ga_ga_ga() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::all_right(),
            case_color: Color::Ansi(33),
            highlight_color: Color::Ansi(7),
            text_color: Color::Ansi(33),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "⏵",
        }
    }

    pub fn night_city_theme_holy_cyber_punk() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::double_lines(),
            case_color: Color::Ansi(96),
            highlight_color: Color::Ansi(45),
            text_color: Color::Ansi(97),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "\u{f06d5}",
        }
    }

    pub fn fluorescent_magenta_cyber_city_theme_i_guess() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::double_lines(),
            case_color: Color::Ansi(95),
            highlight_color: Color::Ansi(7),
            text_color: Color::Ansi(95),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "☣",
        }
    }

    pub fn exactly_cyber_pubk_2077_theme_holy_cow() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::double_lines(),
            case_color: Color::Ansi(96),
            highlight_color: Color::Ansi(45),
            text_color: Color::Ansi(97),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: ">",
        }
    }

    pub fn holy_sweet_but_kinda_light_idk_hurt_my_eyes() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::default(),
            case_color: Color::Ansi(95),
            highlight_color: Color::Ansi(105),
            text_color: Color::Ansi(97),
            text_case_color: Color::Ansi(45),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "♡",
        }
    }

    pub fn mint_theme_very_good_ah_i_think() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::default(),
            case_color: Color::Ansi(96),
            highlight_color: Color::Ansi(106),
            text_color: Color::Ansi(30),
            text_case_color: Color::Ansi(46),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "✿",
        }
    }

    pub fn mint_but_darker_i_like_it() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::default(),
            case_color: Color::Ansi(96),
            highlight_color: Color::Ansi(7),
            text_color: Color::Ansi(96),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "✿",
        }
    }

    pub fn blue_femboy_theme() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::default(),
            case_color: Color::Ansi(44),
            highlight_color: Color::Ansi(106),
            text_color: Color::Ansi(35),
            text_case_color: Color::Ansi(107),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "🎀",
        }
    }

    pub fn witchspring_r_theme_idk() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::double_lines(),
            case_color: Color::Ansi(95),
            highlight_color: Color::Ansi(46),
            text_color: Color::Ansi(97),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "Π🍓",
        }
    }

    pub fn arcane_magic_theme_wow() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::double_lines(),
            case_color: Color::Ansi(93),
            highlight_color: Color::Ansi(44),
            text_color: Color::Ansi(96),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "✨",
        }
    }

    pub fn ocean_simple_theme() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::default(),
            case_color: Color::Ansi(34),
            highlight_color: Color::Ansi(44),
            text_color: Color::Ansi(97),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "▶",
        }
    }

    pub fn forest_theme_save_eyes_ah() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::all_right(),
            case_color: Color::Ansi(32),
            highlight_color: Color::Ansi(92),
            text_color: Color::Ansi(97),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "•",
        }
    }

    pub fn high_contrast_theme_most_user_friendly_ho_ho_ho() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::thick(),
            case_color: Color::Ansi(97),
            highlight_color: Color::Ansi(7),
            text_color: Color::Ansi(97),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: "➤",
        }
    }

    pub fn old_ahh_theme_orz() -> Self {
        MenuOutfit {
            title: "",
            box_case: BoxCaseOutfit::classic(),
            case_color: Color::Ansi(33),
            highlight_color: Color::Ansi(7),
            text_color: Color::Ansi(39),
            text_case_color: Color::Ansi(49),
            max_choices_per_page: 6,
            min_width: 12,
            quit_key: KeyCode::Esc,
            cursor: ">",
        }
    }
}
