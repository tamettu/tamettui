use crossterm::event::KeyCode;
use std::fs::OpenOptions;
use std::io::Write;
use tamettui::{
    BoxCaseOutfit, Color,
    EnterResult::{OkEnter, Quit},
    MenuOutfit, QuestionDetail, TextBarOutfit, get_input_text_bar, get_key, get_multiple_input,
    menu,
};

enum PreviewAction {
    Save,
    EditCurrent,
    Discard,
}

fn main() {
    let text_outfit = TextBarOutfit {
        bar_length: 14,
        bar_case: Some(BoxCaseOutfit::default()),
        ..TextBarOutfit::default()
    };
    let menu_outfit = MenuOutfit::default();

    let mut box_style = QuestionDetail::new_menu(
        "Box Style > ",
        &menu_outfit,
        &[
            "Default (Round)",
            "All Right",
            "Double Lines",
            "Thick",
            "Classic",
            "Apple No Glass",
        ],
    );
    let mut case_color = QuestionDetail::new_typing(
        "Case Color (39 or r,g,b) > ",
        &text_outfit,
        is_valid_color,
        "Enter u16 (e.g. 39) or r,g,b (e.g. 255,182,193)!",
    );
    let mut highlight_color = QuestionDetail::new_typing(
        "Highlight Color (7 or r,g,b) > ",
        &text_outfit,
        is_valid_color,
        "Enter u16 (e.g. 7) or r,g,b (e.g. 255,105,180)!",
    );
    let mut text_color = QuestionDetail::new_typing(
        "Text Color (39 or r,g,b) > ",
        &text_outfit,
        is_valid_color,
        "Enter u16 (e.g. 39) or r,g,b (e.g. 255,255,255)!",
    );
    let mut text_case_color = QuestionDetail::new_typing(
        "Option Bg Color (49 or r,g,b) > ",
        &text_outfit,
        is_valid_color,
        "Enter u16 (e.g. 49) or r,g,b (e.g. 40,42,54)!",
    );
    let mut max_choices = QuestionDetail::new_typing(
        "Max Choices Per Page (u16) > ",
        &text_outfit,
        |s| s.trim().parse::<u16>().is_ok_and(|n| n > 0),
        "Must be a number > 0!",
    );
    let mut min_width = QuestionDetail::new_typing(
        "Min Width (u16) > ",
        &text_outfit,
        |s| s.trim().parse::<u16>().is_ok(),
        "Must be a valid u16 number!",
    );
    let mut cursor = QuestionDetail::new_typing(
        "Cursor Icon (type anything!) > ",
        &text_outfit,
        |_| true,
        "",
    );

    let mut all_questions = [
        &mut box_style,
        &mut case_color,
        &mut highlight_color,
        &mut text_color,
        &mut text_case_color,
        &mut max_choices,
        &mut min_width,
        &mut cursor,
    ];

    loop {
        let Some(custom_outfit) = ask_theme_config(&mut all_questions) else {
            break;
        };

        match preview_and_decide(&custom_outfit) {
            PreviewAction::Save => {
                save_theme_flow(&custom_outfit);
                all_questions.iter_mut().for_each(|q| q.clean_curr_input());
            }
            PreviewAction::EditCurrent => continue,
            PreviewAction::Discard => {
                all_questions.iter_mut().for_each(|q| q.clean_curr_input());
            }
        }
    }
    print!("\x1b[2J\x1b[1;1H");
}

fn is_valid_color(input: &str) -> bool {
    let s = input.trim();
    if s.parse::<u16>().is_ok() {
        return true;
    }
    let parts: Vec<&str> = s.split(',').collect();
    parts.len() == 3 && parts.iter().all(|p| p.trim().parse::<u8>().is_ok())
}

fn parse_color(input: &str, is_bg: bool, fallback: u16) -> Color {
    let s = input.trim();
    if let Ok(code) = s.parse::<u16>() {
        return Color::Ansi(code);
    }
    let parts: Vec<&str> = s.split(',').collect();
    if parts.len() == 3 {
        if let (Ok(r), Ok(g), Ok(b)) = (
            parts[0].trim().parse::<u8>(),
            parts[1].trim().parse::<u8>(),
            parts[2].trim().parse::<u8>(),
        ) {
            return if is_bg {
                Color::BackGroundRgb(r, g, b)
            } else {
                Color::FrontRgb(r, g, b)
            };
        }
    }
    Color::Ansi(fallback)
}

fn format_color_code(color: Color) -> String {
    match color {
        Color::Ansi(c) => format!("Color::Ansi({c})"),
        Color::Front256(c) => format!("Color::Front256({c})"),
        Color::BackGround256(c) => format!("Color::BackGround256({c})"),
        Color::FrontRgb(r, g, b) => format!("Color::FrontRgb({r}, {g}, {b})"),
        Color::BackGroundRgb(r, g, b) => format!("Color::BackGroundRgb({r}, {g}, {b})"),
    }
}

fn ask_theme_config(questions: &mut [&mut QuestionDetail]) -> Option<MenuOutfit<'static>> {
    if let Quit = get_multiple_input(KeyCode::Esc, questions) {
        return None;
    }

    let chosen_box = match questions[0].to_string().as_str() {
        "All Right" => BoxCaseOutfit::all_right(),
        "Double Lines" => BoxCaseOutfit::double_lines(),
        "Thick" => BoxCaseOutfit::thick(),
        "Classic" => BoxCaseOutfit::classic(),
        "Apple No Glass" => BoxCaseOutfit::apple_theme_no_glass(),
        _ => BoxCaseOutfit::default(),
    };

    let chosen_cursor: &'static str = Box::leak(questions[7].to_string().into_boxed_str());

    Some(MenuOutfit {
        title: "Preview Your Theme!",
        box_case: chosen_box,
        case_color: parse_color(&questions[1].to_string(), false, 39),
        highlight_color: parse_color(&questions[2].to_string(), true, 7),
        text_color: parse_color(&questions[3].to_string(), false, 39),
        text_case_color: parse_color(&questions[4].to_string(), true, 49),
        max_choices_per_page: questions[5].to_string().trim().parse().unwrap_or(6),
        min_width: questions[6].to_string().trim().parse().unwrap_or(12),
        quit_key: KeyCode::Esc,
        cursor: chosen_cursor,
    })
}

fn preview_and_decide(outfit: &MenuOutfit) -> PreviewAction {
    print!("\x1b[2J");
    let choices = ["Save it", "I want to change something", "I dont like it"];
    match menu(outfit, &choices, 3, 5) {
        OkEnter(ans) if ans == "Save it" => PreviewAction::Save,
        OkEnter(ans) if ans == "I want to change something" => PreviewAction::EditCurrent,
        _ => PreviewAction::Discard,
    }
}

fn save_theme_flow(outfit: &MenuOutfit) {
    let name_bar_outfit = TextBarOutfit {
        bar_length: 25,
        bar_case: Some(BoxCaseOutfit::default()),
        ..TextBarOutfit::default()
    };

    loop {
        print!(
            "\x1b[2J\x1b[2;2HEnter a valid Rust function name for this theme (e.g. cyber_pink):\r\n"
        );
        let OkEnter(raw_name) = get_input_text_bar(&name_bar_outfit, 4, 2, None) else {
            return;
        };

        let fn_name = raw_name.trim().replace(' ', "_");
        if fn_name.is_empty() {
            continue;
        }

        let confirm_title = format!("Do you sure you want to name this theme to [{}]?", fn_name);
        let confirm_outfit = MenuOutfit {
            title: &confirm_title,
            max_choices_per_page: 2,
            ..MenuOutfit::default()
        };

        print!("\x1b[2J");
        if let OkEnter(ans) = menu(&confirm_outfit, &["Yes", "No"], 3, 2) {
            if ans == "Yes" {
                let box_fn_name = match outfit.box_case.box_top_left {
                    "┌" => "all_right",
                    "╔" => "double_lines",
                    "┏" => "thick",
                    "+" => "classic",
                    "─" => "apple_theme_no_glass",
                    _ => "default",
                };

                let generated_code = format!(
                    "    pub fn {fn_name}() -> Self {{\n        \
                        MenuOutfit {{\n            \
                            title: \"\",\n            \
                            box_case: BoxCaseOutfit::{box_fn_name}(),\n            \
                            case_color: {},\n            \
                            highlight_color: {},\n            \
                            text_color: {},\n            \
                            text_case_color: {},\n            \
                            max_choices_per_page: {},\n            \
                            min_width: {},\n            \
                            quit_key: KeyCode::Esc,\n            \
                            cursor: {:?},\n        \
                        }}\n    }}\n",
                    format_color_code(outfit.case_color),
                    format_color_code(outfit.highlight_color),
                    format_color_code(outfit.text_color),
                    format_color_code(outfit.text_case_color),
                    outfit.max_choices_per_page,
                    outfit.min_width,
                    outfit.cursor
                );

                if let Ok(mut file) = OpenOptions::new()
                    .create(true)
                    .append(true)
                    .open("saved_themes.rs")
                {
                    let _ = writeln!(file, "{generated_code}");
                }

                print!(
                    "\x1b[2J\x1b[2;2H\x1b[32mSaved! Check `saved_themes.rs` and copy-paste into your code.\x1b[0m\r\n"
                );
                print!("\x1b[4;2HPress any key to create another theme...");
                let _ = std::io::stdout().flush();
                let _ = get_key();
                return;
            }
        }

        let retry_outfit = MenuOutfit {
            title: "What next?",
            max_choices_per_page: 2,
            ..MenuOutfit::default()
        };
        print!("\x1b[2J");
        match menu(
            &retry_outfit,
            &["Enter the name again", "Give up and try a new theme"],
            3,
            2,
        ) {
            OkEnter(choice) if choice == "Enter the name again" => continue,
            _ => return,
        }
    }
}
