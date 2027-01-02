use crate::{
    EnterResult::{self, OkEnter},
    Guard, MenuOutfit, RawGuard, TextBarOutfit, get_key,
    menu::{move_page_or_idx, search_option_for_multi_select},
    utils::{check_environment, is_dec_1049h, print_flush},
};
use crossterm::{
    event::{KeyCode, KeyEventKind},
    terminal,
};
use std::{
    fmt::Write as _,
    ops::{Bound, RangeBounds},
};
use unicode_width::UnicodeWidthStr;

fn multi_select_base<'a, R: RangeBounds<usize>, const WITH_SEARCH: bool>(
    menu_outfit: MenuOutfit,
    options: &[&str],
    h: u16,
    c: u16,
    title: &str,
    select_limit: R,
    curr_selected: Option<&[usize]>,
    search_bar_outfit: Option<TextBarOutfit>,
) -> EnterResult<Vec<usize>> {
    if options.is_empty() {
        panic!("\x1b[31m[Err In Multi-select fn init]\x1b[0m: provided empty options");
    }
    check_environment();
    let range_min = match select_limit.start_bound() {
        Bound::Included(&n) => n,
        Bound::Excluded(&n) => n + 1,
        _ => 0,
    };
    let range_max = match select_limit.end_bound() {
        Bound::Included(&n) => n,
        Bound::Excluded(&n) => n.saturating_sub(1),
        _ => usize::MAX,
    };
    if range_min > options.len() {
        panic!(
            "\x1b[31m[Err In Multi-select fn init]\x1b[0m: min select limit: {} is larger than options' qty: {}",
            range_min,
            options.len()
        );
    }
    if range_max < range_min {
        panic!(
            "\x1b[31m[Err In Multi-select fn init]\x1b[0m: Invalid range: {}..{}",
            range_min, range_max
        );
    }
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
    let (terminal_c, terminal_h) = terminal::size().unwrap_or((u16::MAX, u16::MAX));
    let menu_right_pos = c + width as u16 + 5 + menu_outfit.cursor.width() as u16;
    let menu_bottom_pos = h + menu_outfit.max_choices_per_page * 2 + 4;
    let h = h
        .saturating_sub(menu_bottom_pos.checked_sub(terminal_h).unwrap_or(0))
        .max(1);
    let c = c
        .saturating_sub(menu_right_pos.checked_sub(terminal_c).unwrap_or(0))
        .max(1);
    // both Enter and Space is 5 so here compare 5
    let quit_key_len = menu_outfit.quit_key.to_string().len();
    let min_hint_width = quit_key_len.max(5) + 2;
    let next_line = format!("\n\x1b[{c}G");
    let next_line_near_menu = format!(
        "\r\n\x1b[{}G",
        c + width as u16 + 4 + menu_outfit.cursor.width() as u16 + 1
    );
    let mut buf_text = String::new();
    let mut total_selcte = 0;
    let tab_hint_text = format!(
        "\x1b[2J\x1b[{h};{c}H\x1b[{}m{:<min_hint_width$}: select\
        {next_line}[{}]{:<a$}: quit / close hint\
        {next_line}{:<min_hint_width$}: confirm\
        {next_line}{:<min_hint_width$}: close hint\
        {next_line}{:<min_hint_width$}{}\x1b[0m",
        menu_outfit.text_color,
        "[Space]",
        menu_outfit.quit_key,
        "",
        "[Enter]",
        "[Tab]",
        if WITH_SEARCH { "[F]" } else { "" },
        if WITH_SEARCH { ": search options" } else { "" },
        a = min_hint_width - quit_key_len - 2
    );
    let stand_hint = format!(
        "\x1b[{};{}H\x1b[K\x1b[{}m[Tab]: hint{}",
        h + 2,
        c + width as u16 + 4 + menu_outfit.cursor.width() as u16 + 1,
        menu_outfit.text_color,
        if WITH_SEARCH {
            format!("{next_line_near_menu}[F]: search")
        } else {
            "".to_string()
        }
    );
    let range_max_text = if range_max == usize::MAX {
        "∞"
    } else {
        &format!("{}", range_max)
    };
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
            "{stand_hint}\x1b[K{next_line_near_menu}valid range: {range_min}-{range_max_text}",
        );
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
                            let mut is_any_select = false;
                            page.iter().enumerate().for_each(|(idx, &is_selected)| {
                                if is_selected {
                                    is_any_select = true;
                                    let _ = write!(
                                        buf_text,
                                        "{next_line}  ├──• {}",
                                        options[start_idx + idx]
                                    );
                                }
                            });
                            if !is_any_select {
                                let _ = write!(
                                    buf_text,
                                    "\x1b[2m{next_line}  └──• Selected Nothing\x1b[22m"
                                );
                            } else if let Some(idx) = buf_text[old_page_len..].rfind('├') {
                                let abs_idx = old_page_len + idx;
                                buf_text.replace_range(abs_idx..abs_idx + '├'.len_utf8(), "└");
                            }
                            start_idx += pages[page_idx].len();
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
                    print_flush(&tab_hint_text);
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
                    if a == KeyCode::Char('F') && WITH_SEARCH {
                        let curr_selected: Vec<usize> = all_selected
                            .iter()
                            .flatten()
                            .enumerate()
                            .filter_map(|(idx, &state)| if state { Some(idx) } else { None })
                            .collect();
                        if let OkEnter((all_search_idx, res)) = search_option_for_multi_select(
                            h,
                            c,
                            options,
                            menu_outfit,
                            &title,
                            width as u16,
                            search_bar_outfit
                                .expect("search_bar must be Some when WITH_SEARCH is true"),
                            &mut buf_text,
                            &curr_selected,
                        ) {
                            all_search_idx.iter().for_each(|&idx| {
                                let page_idx = idx / max_option_qty_per_page;
                                let in_page_idx = idx % max_option_qty_per_page;
                                let is_select = res.contains(&idx);
                                let state = all_selected[page_idx][in_page_idx];
                                if is_select != state {
                                    all_selected[page_idx][in_page_idx] = is_select;
                                    if is_select {
                                        total_selcte += 1;
                                    } else {
                                        total_selcte -= 1;
                                    }
                                }
                            });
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
/// Draws the menu, paginates the options, and allows the user to select multiple options in raw mode.
///
/// # Panics
///
/// * Panics when the runtime environment is not an interactive terminal.
/// * Panics when the options is empty.
/// * Panics when the max of the range is smaller than the min of the range.
/// * Panics when the min of the range is larger than the length of the options.
///
/// # Examples
///
/// ```no_run
/// use tamettui::{multi_select, MenuOutfit, OkEnter, Quit, InvalidEnter};
///
/// let menu_outfit = MenuOutfit::default();
/// let options = ["US","China","Japan","France","UK","Italy","Germany","Canada","Australia","Brazil","Heaven","Hell"];
/// let result = multi_select(menu_outfit,
///     &options,
///     10,
///     10,
///     "Please select the country(s) you visited this year.",
///     ..,
///     None);
/// match result {
///    OkEnter(opt) => println!("User selected {:?}!",opt),
///    Quit => println!("User Quit"),
///    InvalidEnter(err_msg) => println!("Error: {err_msg}"),
/// }
/// ```
pub fn multi_select<R: RangeBounds<usize>>(
    menu_outfit: MenuOutfit,
    options: &[&str],
    h: u16,
    c: u16,
    title: &str,
    select_limit: R,
    curr_selected: Option<&[usize]>,
) -> EnterResult<Vec<usize>> {
    multi_select_base::<_, false>(
        menu_outfit,
        options,
        h,
        c,
        title,
        select_limit,
        curr_selected,
        None,
    )
}
/// Same as [`multi_select_with_search`], but allows custimizing the search bar
pub fn multi_select_with_custom_search<R: RangeBounds<usize>>(
    menu_outfit: MenuOutfit,
    options: &[&str],
    h: u16,
    c: u16,
    title: &str,
    select_limit: R,
    curr_selected: Option<&[usize]>,
    search_bar_outfit: TextBarOutfit,
) -> EnterResult<Vec<usize>> {
    multi_select_base::<_, true>(
        menu_outfit,
        options,
        h,
        c,
        title,
        select_limit,
        curr_selected,
        Some(search_bar_outfit),
    )
}
/// Same as [`multi_select`], but pressing `F` opens a search bar to filter options
pub fn multi_select_with_search<R: RangeBounds<usize>>(
    menu_outfit: MenuOutfit,
    options: &[&str],
    h: u16,
    c: u16,
    title: &str,
    select_limit: R,
    curr_selected: Option<&[usize]>,
) -> EnterResult<Vec<usize>> {
    let search_bar_outfit = TextBarOutfit::new(
        '|',
        menu_outfit.text_color,
        menu_outfit.highlight_color,
        15,
        menu_outfit.quit_key,
        Some(menu_outfit.box_case),
        menu_outfit.case_color,
    );
    multi_select_with_custom_search(
        menu_outfit,
        options,
        h,
        c,
        title,
        select_limit,
        curr_selected,
        search_bar_outfit,
    )
}
