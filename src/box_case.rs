#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct BoxCaseOutfit<'a> {
    pub box_vec: &'a str,
    pub box_hor: &'a str,
    pub box_top_left: &'a str,
    pub box_top_right: &'a str,
    pub box_bottom_left: &'a str,
    pub box_bottom_right: &'a str,
}
impl<'a> BoxCaseOutfit<'a> {
    pub fn new(
        box_vec: &'a str,
        box_hor: &'a str,
        box_top_left: &'a str,
        box_top_right: &'a str,
        box_bottom_left: &'a str,
        box_bottom_right: &'a str,
    ) -> Self {
        BoxCaseOutfit {
            box_vec,
            box_hor,
            box_top_left,
            box_top_right,
            box_bottom_left,
            box_bottom_right,
        }
    }
    chain_creator! {
        box_vec: &'a str,
        box_hor: &'a str,
        box_top_left: &'a str,
        box_top_right: &'a str,
        box_bottom_left: &'a str,
        box_bottom_right: &'a str,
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
