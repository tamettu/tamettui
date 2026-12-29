use crate::EnterResult::OkEnter;
use crate::get_key;
use crate::menu::move_page_or_idx;
use crate::{
    EnterResult, Guard, MenuOutfit, RawGuard,
    utils::{check_environment, is_dec_1049h, print_flush},
};
use crossterm::event::{KeyCode, KeyEventKind};
use crossterm::terminal;
use std::fmt::Write as _;
use std::ops::{Bound, RangeBounds};
use unicode_width::UnicodeWidthStr;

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
