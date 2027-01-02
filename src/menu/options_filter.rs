use unicode_width::UnicodeWidthStr;

use crate::{
    EnterResult::{self, InvalidEnter, OkEnter, Quit},
    MenuOutfit, TextBarOutfit, get_one_input_text_bar,
    menu::{menu, multi_select},
};

fn match_options<'a>(
    key_word: &str,
    options: &'a [&str],
) -> impl Iterator<Item = (usize, &'a str)> {
    // return the ID and the options iterator
    options
        .iter()
        .enumerate()
        .filter_map(move |(idx, &option)| {
            if option.to_lowercase().contains(&key_word.to_lowercase()) {
                Some((idx, option))
            } else {
                None
            }
        })
}
pub(crate) fn search_option<'a>(
    h: u16,
    c: u16,
    options: &'a [&'a str],
    menu_outfit: MenuOutfit,
    title: &str,
    max_menu_width: u16,
    text_bar_outfit: TextBarOutfit,
    buf_text: &mut String,
    curr_selected: Option<&[usize]>,
) -> EnterResult<(Vec<usize>, Vec<&'a str>, Option<Vec<usize>>)> {
    // return ID list and the options list
    let mut curr_input = String::new();
    let mut curr_options = options.iter().cloned().collect::<Vec<&str>>();
    let mut idxs = Vec::new();
    let near_menu_pos = c + max_menu_width + 5 + menu_outfit.cursor.width() as u16;
    let menu_bottom_pos = h + menu_outfit.max_choices_per_page * 2 + 2;
    loop {
        let pages: Vec<&[&str]> = options
            .chunks(menu_outfit.max_choices_per_page as usize)
            .collect();
        let total_page = pages.len() - 1;
        menu_outfit.show_menu_map(
            h,
            c,
            &curr_options,
            0,
            0,
            total_page,
            max_menu_width as usize,
            title,
            buf_text,
            |_| false,
        );
        match get_one_input_text_bar(
            text_bar_outfit,
            menu_bottom_pos,
            near_menu_pos,
            Some(&curr_input),
        ) {
            Quit => return Quit,
            InvalidEnter(msg) => return InvalidEnter(msg),
            OkEnter(s) => {
                if curr_input != s {
                    curr_input = s;
                } else if !curr_input.is_empty() && !curr_options.is_empty() {
                    let curr_selected = if let Some(cs) = curr_selected {
                        Some(
                            cs.iter()
                                .filter_map(|idx| idxs.iter().position(|a| a == idx))
                                .collect::<Vec<usize>>(),
                        )
                    } else {
                        None
                    };
                    return OkEnter((idxs, curr_options, curr_selected));
                }
            }
        }
        (idxs, curr_options) = match_options(&curr_input, options).unzip();
    }
}
pub(super) fn search_option_for_menu(
    h: u16,
    c: u16,
    options: &[&str],
    menu_outfit: MenuOutfit,
    title: &str,
    max_menu_width: u16,
    text_bar_outfit: TextBarOutfit,
    buf_text: &mut String,
) -> EnterResult<usize> {
    search_option(
        h,
        c,
        options,
        menu_outfit,
        title,
        max_menu_width,
        text_bar_outfit,
        buf_text,
        None,
    )
    .and_then(|(idxs, options, _)| {
        if idxs.len() == 1 {
            return OkEnter(idxs[0]);
        }
        menu(menu_outfit, &options, h, c, title).and_then(|idx| OkEnter(idxs[idx]))
    })
}
pub(super) fn search_option_for_multi_select(
    h: u16,
    c: u16,
    options: &[&str],
    menu_outfit: MenuOutfit,
    title: &str,
    max_menu_width: u16,
    text_bar_outfit: TextBarOutfit,
    buf_text: &mut String,
    curr_selected: &[usize],
) -> EnterResult<(Vec<usize>, Vec<usize>)> {
    search_option(
        h,
        c,
        options,
        menu_outfit,
        title,
        max_menu_width,
        text_bar_outfit,
        buf_text,
        Some(curr_selected),
    )
    .and_then(|(idxs, options, curr_selected)| {
        if idxs.len() == 1 {
            return OkEnter((idxs.clone(), idxs));
        }
        multi_select(
            menu_outfit,
            &options,
            h,
            c,
            title,
            ..,
            curr_selected.as_deref(),
        )
        .and_then(|non_real_idxs| {
            return OkEnter((
                idxs.clone(),
                non_real_idxs.iter().map(|&idx| idxs[idx]).collect(),
            ));
        })
    })
}
