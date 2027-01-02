use crate::{
    Color,
    EnterResult::{self, InvalidEnter, OkEnter, Quit},
    Guard, MenuOutfit, Picture, RawGuard, get_key,
    get_multiple_input::{
        EnterRequire::{self, MultipleChoice, Typing},
        QuestionDetailShortLive,
    },
    menu,
    utils::{check_environment, print_flush},
};
use crossterm::{event::KeyCode, terminal};
use std::borrow::Cow;
use unicode_width::UnicodeWidthStr;

fn get_all_is_pass<'a, 'b>(all_questions: &[QuestionDetailShortLive<'a, 'b>]) -> Vec<bool> {
    all_questions
        .iter()
        .map(|question| match &question.enter_require {
            Typing(typ_detial) => typ_detial.get_first_err(&question.curr_input).is_none(),
            MultipleChoice(_) => !question.curr_input.is_empty(),
            EnterRequire::MultiSelect(_) => !question.curr_input.is_empty(),
        })
        .collect()
}
fn get_multiple_input_base<'a, 'b, F: Fn()>(
    show_img: F,
    all_questions: &mut [QuestionDetailShortLive<'a, 'b>],
    quit_key: KeyCode,
) -> EnterResult<()> {
    check_environment();
    let _rg = RawGuard::new();
    let _layer_guard = Guard::new(|| {
        print_flush("\x1b[?1049l\x1b[?7h");
    });
    let max_idx = all_questions.len();
    let mut is_all_pass = get_all_is_pass(all_questions);
    let mut curr_idx = 0;
    let mut err_messagesc = "".to_string();
    let mut curr_height: u16 = 2;
    let mut enter_box_c: Vec<u16> = Vec::with_capacity(all_questions.len());
    let mut enter_box_h: Vec<u16> = Vec::with_capacity(all_questions.len());
    let hints_real_h: Vec<u16> = all_questions
        .iter()
        .map(|question| {
            let old_height = curr_height;
            curr_height += 1 + question.hint.lines().count() as u16;
            enter_box_h.push(curr_height - 2);
            enter_box_c.push(
                question
                    .hint
                    .lines()
                    .last()
                    .map(|last_line| {
                        if enter_box_h[enter_box_h.len() - 1] != 1 {
                            // if too long go to next line will have 3 more space so trim start
                            last_line.trim_start().width() as u16
                        } else {
                            last_line.width() as u16
                        }
                    })
                    .unwrap_or(1),
            );
            old_height
        })
        .collect();
    let finish_h = curr_height;
    print_flush("\x1b[?1049h\x1b[?25l\x1b[?7l");
    let mut text_buff = String::new();
    loop {
        let _ = terminal::enable_raw_mode();
        text_buff.clear();
        text_buff.push_str("\x1b[2J");
        all_questions
            .iter()
            .enumerate()
            .for_each(|(idx, question)| {
                let hint = &question.hint;
                let user_input = &question.curr_input;
                text_buff.push_str(&format!(
                    "\x1b[{};1H\x1b[{}m{}. {hint}{}\x1b[0m",
                    hints_real_h[idx],
                    if curr_idx == idx { 1 } else { 90 },
                    idx + 1,
                    user_input,
                ))
            });
        text_buff.push_str(&format!(
            "\x1b[?25l\x1b[{};1H\x1b[{}mFinish\x1b[0m
            \x1b[90m\x1b[2m
            \r[a / d]:left/right [w/s]:up/down
            \r[Enter]:select     [{}]:quit\x1b[0m
            \r\x1b[K\x1b[1G\x1b[5m{err_messagesc}\x1b[0m",
            finish_h,
            if curr_idx == max_idx { 1 } else { 90 },
            quit_key,
        ));
        print_flush(&text_buff);
        show_img();
        match get_key() {
            Some(a) if !a.is_release() => match a.code {
                key if key == quit_key => {
                    return Quit;
                }
                key if key == KeyCode::Enter => {
                    if curr_idx == max_idx {
                        let all_non_pass: Vec<usize> = is_all_pass
                            .iter()
                            .enumerate()
                            .filter_map(|(idx, pass)| if !pass { Some(idx + 1) } else { None })
                            .collect();
                        if all_non_pass.is_empty() {
                            return OkEnter(());
                        }
                        err_messagesc = format!(
                            "Question(s): \x1b[1m\x1b[{}m{}\x1b[39m\x1b[22m \
                            isnt pass yet. \r\nPlease check them!",
                            Color::FrontRgb(245, 232, 183),
                            all_non_pass
                                .iter()
                                .map(|idk| idk.to_string())
                                .collect::<Vec<String>>()
                                .join(", ")
                        );
                        continue;
                    }
                    let ans = all_questions[curr_idx]
                        .get_input(enter_box_h[curr_idx], enter_box_c[curr_idx] + 2);
                    match ans {
                        OkEnter(_) => {
                            is_all_pass[curr_idx] = true;
                            err_messagesc = "".to_string();
                        }
                        InvalidEnter(msg) => {
                            err_messagesc = msg;
                            is_all_pass[curr_idx] = false;
                        }
                        _ => continue,
                    }
                }
                key if key == KeyCode::Char('w') || key == KeyCode::Up => {
                    curr_idx = if curr_idx == 0 { max_idx } else { curr_idx - 1 }
                }
                key if key == KeyCode::Char('s') || key == KeyCode::Down => {
                    curr_idx = if curr_idx == max_idx { 0 } else { curr_idx + 1 }
                }
                _ => continue,
            },
            _ => continue,
        }
    }
}
fn auto_split_hint<'a, 'b>(all_questions: &mut [QuestionDetailShortLive<'a, 'b>], max_width: u16) {
    let text_buff_capacity = max_width as usize * 2;
    for question in all_questions.iter_mut() {
        if question.hint.width() > max_width as usize {
            let mut text_buff = String::with_capacity(text_buff_capacity);
            let hint_words = question.hint.split(" ").collect::<Vec<&str>>();
            let mut start = 0;
            let mut curr_width = hint_words[0].width();
            for idx in 1..hint_words.len() {
                let next_width = curr_width + hint_words[idx].width() + 1;
                if next_width < max_width as usize {
                    curr_width = next_width;
                    continue;
                }
                // add 3 space because i want all lines are same place
                // since get multiple input will add a "n. " while is exactly 3 space
                text_buff.push_str(&format!(
                    "   {} \r\n",
                    hint_words[start..idx].join(" ").trim_end()
                ));
                start = idx;
                curr_width = hint_words[idx].width();
            }
            if start < hint_words.len() {
                text_buff.push_str(&format!(
                    "   {} ",
                    &hint_words[start..].join(" ").trim_end()
                ));
            }
            // trim start here because first one if add 3 space + "n. " will turn to 6 so trim it
            question.hint = Cow::Owned(text_buff.trim_start().to_string());
        }
    }
}
fn get_page_option_range_if_too_long<'a, 'b>(
    all_questions: &mut [QuestionDetailShortLive<'a, 'b>],
    max_height: u16,
    max_width: u16,
) -> Vec<(u16, u16)> {
    let max_height = max_height.max(3);
    let max_width = max_width.max(16);
    auto_split_hint(all_questions, max_width);
    let questions_amount = all_questions.len();
    let mut new_page_idxs: Vec<(u16, u16)> = vec![];
    let mut curr_height = 1;
    let mut start_idx = 0;
    for (idx, question) in all_questions.iter().enumerate() {
        let next_height = curr_height + 1 + question.hint.lines().count();
        if next_height as u16 <= max_height || idx as u16 == start_idx {
            curr_height = next_height;
            continue;
        }
        curr_height = next_height - curr_height;
        new_page_idxs.push((start_idx, (idx - 1) as u16));
        start_idx = idx as u16;
    }
    if (start_idx as usize) < questions_amount {
        new_page_idxs.push((start_idx, questions_amount as u16 - 1))
    }
    new_page_idxs
}
fn get_multiple_input_fixed_size_base<'a, 'b, F: Fn()>(
    show_img: F,
    all_questions: &mut [QuestionDetailShortLive<'a, 'b>],
    quit_key: KeyCode,
    max_height: u16,
    max_width: u16,
    menu_outfit: MenuOutfit,
) -> EnterResult<()> {
    let _close_7_n_layer_guard = Guard::new(|| {
        print_flush("\x1b[?1049l\x1b[?7h");
    });
    print_flush("\x1b[7l");
    let this_menu_outfit = menu_outfit.max_choices_per_page(max_height / 2);
    let one_page_questions =
        get_page_option_range_if_too_long(all_questions, max_height, max_width);
    if one_page_questions.len() <= 1 {
        return get_multiple_input_base(show_img, all_questions, quit_key);
    }
    let mut options_not_str: Vec<String> = vec![];
    for (idx, curr_page_idx) in one_page_questions.iter().enumerate() {
        let (start_idx, end_idx) = curr_page_idx;
        options_not_str.push(format!("{idx}. Questions {start_idx}-{end_idx}"));
    }
    let mut options = options_not_str
        .iter()
        .map(|s| s.as_str())
        .collect::<Vec<&str>>();
    options.push("Finish");
    let mut is_all_pages_pass: Vec<bool> = one_page_questions
        .iter()
        .map(|(s_idx, e_idx)| {
            !get_all_is_pass(&all_questions[(*s_idx as usize)..=(*e_idx as usize)])
                .iter()
                .any(|pass| !pass)
        })
        .collect();
    loop {
        print_flush("\x1b[?1049h\x1b[2J");
        let option = menu(
            this_menu_outfit,
            &options,
            1,
            1,
            "Please Select One Page\r\nto answer questions",
        );
        if let Quit = option {
            return Quit;
        }
        if let OkEnter(o) = option {
            if o != one_page_questions.len() {
                let (start_idx, end_idx) = one_page_questions[o];
                let result = get_multiple_input_base(
                    &show_img,
                    &mut all_questions[(start_idx as usize)..=(end_idx as usize)],
                    quit_key,
                );
                if let OkEnter(_) = result {
                    is_all_pages_pass[o] = true;
                }
                if let InvalidEnter(_) = result {
                    is_all_pages_pass[o] = false;
                }
            } else {
                let all_non_pass: Vec<usize> = is_all_pages_pass
                    .iter()
                    .enumerate()
                    .filter_map(|(idx, pass)| if !pass { Some(idx) } else { None })
                    .collect();
                if all_non_pass.is_empty() {
                    return OkEnter(());
                }
                println!(
                    "\x1b[?1049h\x1b[2J\x1b[1H\
                    Page(s): \x1b[1m\x1b[{}m{}\x1b[0m isnt pass yet. \r\nPlease check them\
                    \r\nPlease enter any key to continue.",
                    Color::FrontRgb(245, 232, 183),
                    all_non_pass
                        .iter()
                        .map(|idx| options[*idx].split(".").next().unwrap_or(""))
                        .collect::<Vec<&str>>()
                        .join(", ")
                );
                get_key();
                print_flush("\x1b[?1049l");
            }
        }
    }
}

/// Shows the hints from the [`QuestionDetail`] automatically.
///
/// Run [`QuestionDetail::get_input`] when user press enter while highlighting the question's hint.
///
/// # Panics
///
/// Panics when the runtime environment is not an interactive terminal.
///
/// # Examples
///
/// ```no_run
/// use tamettui::{KeyCode, TextBarOutfit, MenuOutfit, QuestionDetail, get_multiple_input};
///
/// let tbo = TextBarOutfit::default();
/// let mo = MenuOutfit::default();
/// let dummy = ["dummy1", "dummy2"];
/// let mut q1 = QuestionDetail::new_typing("Q1 > ", tbo);
/// let mut q2 = QuestionDetail::new_menu("Q2 > ", mo, &dummy);
///
/// let result = get_multiple_input(KeyCode::Esc, &mut [(&mut q1).into(), (&mut q2).into()]);
/// ```
///
/// Use [`inputs!`] to save your time!
pub fn get_multiple_input<'a, 'b>(
    quit_key: KeyCode,
    all_questions: &mut [QuestionDetailShortLive<'a, 'b>],
) -> EnterResult<()> {
    get_multiple_input_base(|| (), all_questions, quit_key)
}
/// Same as [`get_multiple_input`], but also renders a [`Picture`].
///
/// Use [`inputspic!`] to save your time!
pub fn get_multiple_input_picture<'a, 'b>(
    quit_key: KeyCode,
    picture: &Picture,
    all_questions: &mut [QuestionDetailShortLive<'a, 'b>],
) -> EnterResult<()> {
    get_multiple_input_base(|| picture.show_img(), all_questions, quit_key)
}
/// Same as [`get_multiple_input`], but limits the size of the questions.
///
/// * Hint that longer than c will across into next line until it is equal or smaller than c.
/// * Question that longer than h will across into next page. (using menu to browse all pages)
///
/// * h = max height
/// * c = max width
///
/// use [`inputs_fixed!`] to save your time!
pub fn get_multiple_input_fixed_size<'a, 'b>(
    quit_key: KeyCode,
    all_questions: &mut [QuestionDetailShortLive<'a, 'b>],
    h: u16,
    c: u16,
    menu_outfit: MenuOutfit,
) -> EnterResult<()> {
    get_multiple_input_fixed_size_base(|| (), all_questions, quit_key, h, c, menu_outfit)
}
/// Same as [`get_multiple_input_fixed_size`], but also renders a [`Picture`].
///
/// Use [`inputspic_fixed!`] to save your time!
pub fn get_multiple_input_picture_fixed_size<'a, 'b>(
    quit_key: KeyCode,
    picture: &Picture,
    all_questions: &mut [QuestionDetailShortLive<'a, 'b>],
    h: u16,
    c: u16,
    menu_outfit: MenuOutfit,
) -> EnterResult<()> {
    get_multiple_input_fixed_size_base(
        || picture.show_img(),
        all_questions,
        quit_key,
        h,
        c,
        menu_outfit,
    )
}
