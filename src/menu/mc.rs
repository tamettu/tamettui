use crossterm::{
    event::{KeyCode, KeyEventKind},
    terminal,
};
use unicode_width::UnicodeWidthStr;

use crate::{
    EnterResult::{self, OkEnter},
    Guard, MenuOutfit, RawGuard, get_key,
    menu::move_page_or_idx,
    utils::{check_environment, print_flush},
};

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
