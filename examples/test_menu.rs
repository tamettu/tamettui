// use crossterm::event::KeyCode;
// use std::fs::OpenOptions;
// use std::io::Write;
// use tamettui::{
//     BoxCaseOutfit, Color,
//     EnterResult::{OkEnter, Quit},
//     MenuOutfit, QuestionDetail, TextBarOutfit, get_input_text_bar, get_key, get_multiple_input,
//     menu,
// };

// enum PreviewAction {
//     Save,
//     EditCurrent,
//     Discard,
// }

// fn main() {
//     let text_outfit = TextBarOutfit::default()
//         .bar_length(14)
//         .bar_case(BoxCaseOutfit::default());

//     let mut box_style = QuestionDetail::new_menu(
//         "Box Style > ",
//         MenuOutfit::default(),
//         &[
//             "Default (Round)",
//             "All Right",
//             "Double Lines",
//             "Thick",
//             "Classic",
//             "Apple No Glass",
//         ],
//     );

//     let mut case_color = QuestionDetail::new_typing("Case Color (39 or r,g,b) > ", text_outfit)
//         .with_require(is_valid_color);

//     let mut highlight_color =
//         QuestionDetail::new_typing("Highlight Color (7 or r,g,b) > ", text_outfit)
//             .with_require(is_valid_color);

//     let mut text_color = QuestionDetail::new_typing("Text Color (39 or r,g,b) > ", text_outfit)
//         .with_require(is_valid_color);

//     let mut text_case_color =
//         QuestionDetail::new_typing("Option Bg Color (49 or r,g,b) > ", text_outfit)
//             .with_require(is_valid_color);

//     let mut max_choices = QuestionDetail::new_typing("Max Choices Per Page (u16) > ", text_outfit)
//         .with_require(|s| match s.trim().parse::<u16>() {
//             Ok(n) if n > 0 => Ok(()),
//             Ok(_) => Err("Must be greater than 0!".into()),
//             Err(_) => Err("Must be a valid u16 number!".into()),
//         });

//     let mut min_width =
//         QuestionDetail::new_typing("Min Width (u16) > ", text_outfit).with_require(|s| {
//             s.trim()
//                 .parse::<u16>()
//                 .map(|_| ())
//                 .map_err(|_| "Must be a valid u16 number!".into())
//         });

//     let mut cursor = QuestionDetail::new_typing("Cursor Icon (type anything!) > ", text_outfit);

//     let mut all_questions = [
//         &mut box_style.into(),
//         &mut case_color.into(),
//         &mut highlight_color.into(),
//         &mut text_color.into(),
//         &mut text_case_color.into(),
//         &mut max_choices.into(),
//         &mut min_width.into(),
//         &mut cursor.into(),
//     ];

//     loop {
//         let Some(custom_outfit) = ask_theme_config(&mut all_questions) else {
//             break;
//         };

//         match preview_and_decide(&custom_outfit) {
//             PreviewAction::Save => {
//                 save_theme_flow(&custom_outfit);
//                 all_questions.iter_mut().for_each(|q| q.clear());
//             }
//             PreviewAction::EditCurrent => continue,
//             PreviewAction::Discard => {
//                 all_questions.iter_mut().for_each(|q| q.clear());
//             }
//         }
//     }

//     print!("\x1b[2J\x1b[1;1H");
// }

// fn is_valid_color(input: &str) -> Result<(), String> {
//     let s = input.trim();
//     if s.is_empty() {
//         return Err("Color cannot be empty! Enter u16 (e.g. 39) or r,g,b.".into());
//     }
//     if s.parse::<u16>().is_ok() {
//         return Ok(());
//     }
//     let parts: Vec<&str> = s.split(',').collect();
//     if parts.len() != 3 {
//         return Err("Format must be u16 (e.g. 39) or r,g,b (e.g. 255,182,193)!".into());
//     }
//     for (idx, part) in parts.iter().enumerate() {
//         if part.trim().parse::<u8>().is_err() {
//             let channel = ["R", "G", "B"][idx];
//             return Err(format!(
//                 "Invalid {} value '{}': must be 0~255!",
//                 channel,
//                 part.trim()
//             ));
//         }
//     }
//     Ok(())
// }

// fn parse_color(input: &str, is_bg: bool, fallback: u8) -> Color {
//     let s = input.trim();
//     if let Ok(code) = s.parse::<u8>() {
//         return Color::Ansi(code);
//     }
//     let parts: Vec<&str> = s.split(',').collect();
//     if parts.len() == 3 {
//         if let (Ok(r), Ok(g), Ok(b)) = (
//             parts[0].trim().parse::<u8>(),
//             parts[1].trim().parse::<u8>(),
//             parts[2].trim().parse::<u8>(),
//         ) {
//             return if is_bg {
//                 Color::BackgroundRgb(r, g, b)
//             } else {
//                 Color::FrontRgb(r, g, b)
//             };
//         }
//     }
//     Color::Ansi(fallback)
// }

// fn format_color_code(color: Color) -> String {
//     match color {
//         Color::Ansi(c) => format!("Color::Ansi({c})"),
//         Color::Front256(c) => format!("Color::Front256({c})"),
//         Color::Background256(c) => format!("Color::Background256({c})"),
//         Color::FrontRgb(r, g, b) => format!("Color::FrontRgb({r}, {g}, {b})"),
//         Color::BackgroundRgb(r, g, b) => format!("Color::BackgroundRgb({r}, {g}, {b})"),
//     }
// }

// fn ask_theme_config<D>(questions: &mut [&mut QuestionDetail<D>]) -> Option<MenuOutfit<'static>> {
//     if let Quit = get_multiple_input(KeyCode::Esc, questions) {
//         return None;
//     }

//     let chosen_box = match questions[0].to_string().as_str() {
//         "All Right" => BoxCaseOutfit::all_right(),
//         "Double Lines" => BoxCaseOutfit::double_lines(),
//         "Thick" => BoxCaseOutfit::thick(),
//         "Classic" => BoxCaseOutfit::classic(),
//         "Apple No Glass" => BoxCaseOutfit::apple_theme_no_glass(),
//         _ => BoxCaseOutfit::default(),
//     };

//     let chosen_cursor: &'static str = Box::leak(questions[7].to_string().into_boxed_str());

//     Some(
//         MenuOutfit::default()
//             .box_case(chosen_box)
//             .case_color(parse_color(&questions[1].to_string(), false, 39))
//             .highlight_color(parse_color(&questions[2].to_string(), true, 7))
//             .text_color(parse_color(&questions[3].to_string(), false, 39))
//             .text_case_color(parse_color(&questions[4].to_string(), true, 49))
//             .max_choices_per_page(questions[5].to_string().trim().parse().unwrap_or(6))
//             .min_width(questions[6].to_string().trim().parse().unwrap_or(12))
//             .quit_key(KeyCode::Esc)
//             .cursor(chosen_cursor),
//     )
// }

// fn preview_and_decide(outfit: &MenuOutfit) -> PreviewAction {
//     print!("\x1b[2J");
//     let choices = ["Save it", "I want to change something", "I dont like it"];
//     match menu(outfit.clone(), &choices, 3, 5, "Preview Your Theme!") {
//         OkEnter(0) => PreviewAction::Save,
//         OkEnter(1) => PreviewAction::EditCurrent,
//         _ => PreviewAction::Discard,
//     }
// }

// fn save_theme_flow(outfit: &MenuOutfit) {
//     let name_bar_outfit = TextBarOutfit::default()
//         .bar_length(25)
//         .bar_case(BoxCaseOutfit::default());

//     loop {
//         print!(
//             "\x1b[2J\x1b[2;2HEnter a valid Rust function name for this theme (e.g. cyber_pink):\r\n"
//         );
//         let OkEnter(raw_name) = get_input_text_bar(name_bar_outfit, 4, 2, None) else {
//             return;
//         };
//         let fn_name = raw_name.trim().replace(' ', "_");
//         if fn_name.is_empty() {
//             continue;
//         }

//         let confirm_title = format!("Do you sure you want to name this theme to [{}]?", fn_name);
//         let confirm_outfit = MenuOutfit::default().max_choices_per_page(2);

//         print!("\x1b[2J");
//         if let OkEnter(0) = menu(confirm_outfit, &["Yes", "No"], 3, 2, &confirm_title) {
//             let box_fn_name = match outfit.box_case.box_top_left {
//                 "┌" => "all_right",
//                 "╔" => "double_lines",
//                 "┏" => "thick",
//                 "+" => "classic",
//                 "─" => "apple_theme_no_glass",
//                 _ => "default",
//             };

//             let generated_code = format!(
//                 "    pub fn {fn_name}() -> Self {{\n        \
//                     MenuOutfit::default()\n            \
//                         .box_case(BoxCaseOutfit::{box_fn_name}())\n            \
//                         .case_color({})\n            \
//                         .highlight_color({})\n            \
//                         .text_color({})\n            \
//                         .text_case_color({})\n            \
//                         .max_choices_per_page({})\n            \
//                         .min_width({})\n            \
//                         .quit_key(KeyCode::Esc)\n            \
//                         .cursor({:?})\n    }}\n",
//                 format_color_code(outfit.case_color),
//                 format_color_code(outfit.highlight_color),
//                 format_color_code(outfit.text_color),
//                 format_color_code(outfit.text_case_color),
//                 outfit.max_choices_per_page,
//                 outfit.min_width,
//                 outfit.cursor
//             );

//             if let Ok(mut file) = OpenOptions::new()
//                 .create(true)
//                 .append(true)
//                 .open("saved_themes.rs")
//             {
//                 let _ = writeln!(file, "{generated_code}");
//             }

//             print!(
//                 "\x1b[2J\x1b[2;2H\x1b[32mSaved! Check `saved_themes.rs` and copy-paste into your code.\x1b[0m\r\n"
//             );
//             print!("\x1b[4;2HPress any key to create another theme...");
//             let _ = std::io::stdout().flush();
//             let _ = get_key();
//             return;
//         }

//         let retry_outfit = MenuOutfit::default().max_choices_per_page(2);
//         print!("\x1b[2J");
//         match menu(
//             retry_outfit,
//             &["Enter the name again", "Give up and try a new theme"],
//             3,
//             2,
//             "What next?",
//         ) {
//             OkEnter(0) => continue,
//             _ => return,
//         }
//     }
// }

fn main() {}
