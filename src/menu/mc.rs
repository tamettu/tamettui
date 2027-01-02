use crate::{
    EnterResult::{self, OkEnter},
    Guard, MenuOutfit, RawGuard, TextBarOutfit, get_key,
    menu::{move_page_or_idx, search_option_for_menu},
    utils::{check_environment, print_flush},
};
use crossterm::{
    event::{KeyCode, KeyEventKind},
    terminal,
};
use unicode_width::UnicodeWidthStr;

fn menu_base<const WITH_SEARCH: bool>(
    menu_outfit: MenuOutfit,
    options: &[&str],
    h: u16,
    c: u16,
    title: &str,
    search_bar: Option<TextBarOutfit>,
) -> EnterResult<usize> {
    if options.is_empty() {
        panic!("\x1b[31m[Err In Menu fn init]\x1b[0m: provided empty options")
    }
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
    let mut width = options.iter().map(|o| o.width()).max().expect(
            "\r\x1b[31mErr: cant read the options.\nPlease check is there anything options in the array that u just provide!\x1b[0m"
        );
    if width < menu_outfit.min_width as usize {
        width = menu_outfit.min_width as usize;
    }
    let (terminal_c, terminal_h) = terminal::size().unwrap_or((u16::MAX, u16::MAX));
    let menu_right_pos = c + width as u16 + 5 + menu_outfit.cursor.width() as u16;
    let menu_bottom_pos = h + menu_outfit.max_choices_per_page * 2 + 5;
    let h = h
        .saturating_sub(menu_bottom_pos.checked_sub(terminal_h).unwrap_or(0))
        .max(1);
    let c = c
        .saturating_sub(menu_right_pos.checked_sub(terminal_c).unwrap_or(0))
        .max(1);

    let mut curr_index = 0;
    let mut curr_page = 0;
    let pages: Vec<&[&str]> = options.chunks(max_option_qty_per_page).collect();
    let total_page = pages.len() - 1;
    let title = if WITH_SEARCH {
        &format!(
            "{title}\x1b[{};{}H\x1b[{}m[F]: search\x1b[0m\x1b[{h}H",
            h + 2,
            c as usize + width + 4 + menu_outfit.cursor.width() + 1,
            menu_outfit.text_color
        )
    } else {
        title
    };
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
                    if a == KeyCode::Char('F') && WITH_SEARCH {
                        if let OkEnter(result) = search_option_for_menu(
                            h,
                            c,
                            options,
                            menu_outfit,
                            title,
                            width as u16,
                            search_bar.expect("search_bar must be Some when WITH_SEARCH is true"),
                            &mut buf_text,
                        ) {
                            return OkEnter(result);
                        };
                    }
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
/// Draws the menu, paginates the options, and allows the user to select an option in raw mode.
///
/// # Panics
///
/// * Panics when the runtime environment is not an interactive terminal.
/// * Panics when the options is empty.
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
    menu_base::<false>(menu_outfit, options, h, c, title, None)
}
/// Same as [`menu_with_search`], but allows custimizing the search bar
pub fn menu_with_custom_search(
    menu_outfit: MenuOutfit,
    options: &[&str],
    h: u16,
    c: u16,
    title: &str,
    search_bar_outfit: TextBarOutfit,
) -> EnterResult<usize> {
    menu_base::<true>(menu_outfit, options, h, c, title, Some(search_bar_outfit))
}
/// Same as [`menu`], but pressing `F` opens a search bar to filter options
pub fn menu_with_search(
    menu_outfit: MenuOutfit,
    options: &[&str],
    h: u16,
    c: u16,
    title: &str,
) -> EnterResult<usize> {
    let search_bar_outfit = TextBarOutfit::new(
        '|',
        menu_outfit.text_color,
        menu_outfit.highlight_color,
        15,
        menu_outfit.quit_key,
        Some(menu_outfit.box_case),
        menu_outfit.case_color,
    );
    menu_with_custom_search(menu_outfit, options, h, c, title, search_bar_outfit)
}
