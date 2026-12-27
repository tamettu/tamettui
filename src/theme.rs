use crate::{BoxCaseOutfit, Color, KeyCode, MenuOutfit};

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

// bar theme
impl Default for BoxCaseOutfit<'_> {
    fn default() -> Self {
        BoxCaseOutfit {
            box_vec: "│",
            box_hor: "─",
            box_top_left: "╭",
            box_top_right: "╮",
            box_bottom_left: "╰",
            box_bottom_right: "╯",
        }
    }
}
impl BoxCaseOutfit<'static> {
    pub const fn all_right() -> Self {
        BoxCaseOutfit {
            box_vec: "│",
            box_hor: "─",
            box_top_left: "┌",
            box_top_right: "┐",
            box_bottom_left: "└",
            box_bottom_right: "┘",
        }
    }
    pub const fn double_lines() -> Self {
        BoxCaseOutfit {
            box_vec: "║",
            box_hor: "═",
            box_top_left: "╔",
            box_top_right: "╗",
            box_bottom_left: "╚",
            box_bottom_right: "╝",
        }
    }
    pub const fn thick() -> Self {
        BoxCaseOutfit {
            box_vec: "┃",
            box_hor: "━",
            box_top_left: "┏",
            box_top_right: "┓",
            box_bottom_left: "┗",
            box_bottom_right: "┛",
        }
    }
    pub const fn classic() -> Self {
        BoxCaseOutfit {
            box_vec: "|",
            box_hor: "-",
            box_top_left: "+",
            box_top_right: "+",
            box_bottom_left: "+",
            box_bottom_right: "+",
        }
    }
    pub const fn apple_theme_no_glass() -> Self {
        BoxCaseOutfit {
            box_vec: " ",
            box_hor: "─",
            box_top_left: "─",
            box_top_right: "─",
            box_bottom_left: "─",
            box_bottom_right: "─",
        }
    }
}
