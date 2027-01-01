[Crates.io](https://crates.io/crates/tamettui/) 
[GitHub](https://github.com/tamettu/tamettui)
# Intro
This is a lightweight crate that
provides some simple tools for TUI apps.

# Features
1. All UI elements are configurable and can be repositioned in the terminal.
2. This crate only uses `crossterm` and `unicode_width`.
3. Supports fluent method chaining (builder-style) for `MenuOutfit`, `TextBarOutfit`, `BoxCaseOutfit`, and `QuestionDetail`.
4. IDK, fast, maybe not fast, but should be light idk.

# Try it yourselves!
  - Run `git clone https://github.com/tamettu/tamettui.git && cd tamettui && cargo run --example demo` to try all features interactively!
    
  - After tried above one, run `cargo run --example test_menu` to custom youe own menu outfit! (test_menu is wrote by AI if have bug find AI dont find me)


# Showcase (get_multiple_input)(picture version)
## Text Bar (default):
![Text Bar](https://github.com/tamettu/tamettui/blob/main/show_things/show_text_bar.png?raw=true)
## Menu (not default)
![Menu](https://github.com/tamettu/tamettui/blob/main/show_things/show_menu.png?raw=true)
## Video
![Text Bar](https://github.com/tamettu/tamettui/blob/main/show_things/show_bar.gif?raw=true)
![Menu](https://github.com/tamettu/tamettui/blob/main/show_things/show_menu.gif?raw=true)
## Demo Video (v0.5.0)
![demo](https://github.com/tamettu/tamettui/blob/main/show_things/show_demo.gif?raw=true)

# Code example
## 1. Input like using python:
```rust
use tamettui::get_input;

let name = get_input("What is your name? ").unwrap_or("Guest".to_string());
println!("Hello, {name}!");
```

## 2. Easy to edit text bar:
```rust
use tamettui::{BoxCaseOutfit, EnterResult, TextBarOutfit, get_input_text_bar};

let outfit = TextBarOutfit::default().bar_case(Some(BoxCaseOutfit::default()));
if let EnterResult::OkEnter(age) = get_input_text_bar(outfit, 2, 2, None) {
    println!("Age: {age}");
}
```

## 3. Fixed menu (built-in theme):
```rust
use tamettui::{EnterResult, MenuOutfit, menu};

let outfit = MenuOutfit::sophia_butterfly_theme_holy_beautiful_character_ah();
let colors = ["pink", "white", "black", "blue"];
if let EnterResult::OkEnter(idx) = menu(outfit, &colors, 5, 5, "Pick a theme color:") {
    println!("Selected: {}", colors[idx]);
}
```
## 4. Everyone's favorite tool for multiple elements:
```rust
use std::fmt::Write as _;
use tamettui::{EnterResult::OkEnter, MenuOutfit, multi_select_with_search};

let outfit = MenuOutfit::cyberpunk_2077().max_choice_per_page(3);
let electives = [
    "Physics",
    "Chemistry",
    "Biology",
    "Geography",
    "History",
    "Economics",
    "Philosophy"];
let student_selected_electives = multi_select_with_search(outfit,
    &electives,
    1,
    1,
    "Please select the elective(s) you took.",
    &(1..=4),
    None);
if let OkEnter(sse) = student_selected_electives {
    let mut buf_text = "\x1b[1;1HYou selected:".to_string();
    for &elective in sse.iter(){
        let _ = write!(buf_text, "\r\n\t• {}",electives[elective]);
    }
    println!("{buf_text}");
}
```
## 4. Multiple inputs with follow-up:
```rust
use crossterm::event::KeyCode;
use tamettui::{
    BoxCaseOutfit, EnterResult, MenuOutfit, QuestionDetail, TextBarOutfit, get_input_text_bar,
    inputs,
};

let text_outfit = TextBarOutfit::default().bar_case(Some(BoxCaseOutfit::default()));
let menu_outfit = MenuOutfit::sophia_butterfly_theme_holy_beautiful_character_ah();

let mut id = QuestionDetail::new_typing("Staff ID > ", text_outfit)
    .with_require_no_empty_msg("ID can't be empty!")
    .with_require_digits_msg("Invalid ID!");

let mut gender = QuestionDetail::new_menu(
    "Gender > ",
    menu_outfit,
    &["Male", "Female", "Other", "N/A"],
)
.on_select("Other", |h, c| {
    let bar = TextBarOutfit::default()
        .bar_length(14)
        .bar_case(Some(BoxCaseOutfit::double_lines()));
    get_input_text_bar(bar, h, c, None)
});

if let EnterResult::OkEnter(()) = inputs!(KeyCode::Esc, id, gender) {
    println!("Submitted: {}, {}", id.answer(), gender.answer());
}
```

> - Click [Here](examples/demo.rs) for more examples.
