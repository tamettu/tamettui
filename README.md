[![Crates.io](https://shields.io)](https://crates.io/crates/tamettui/) 
[![GitHub](https://shields.io)](https://github.com/tamettu/tamettui)
# Intro
This is a lightweight crate that
provides some simple tools for TUI apps.

# Fns 
## get_input
  - `get_input`: gets user input like Python's `input()`
  
  - `get_input_text_bar`: gets user input within a fixed-width bar
  that allows easy text editing (and looks fancier)
  
  - `get_key`: captures a user key press
## menu
  - `menu`: shows a fancy menu that limits user input
## get_multiple_input
  - `get_multiple_input`: takes a list of questions,
  shows all questions automatically, and supports typing or
  multiple-choice options to let users input more conveniently.

  - `get_multiple_input_picture`: same as the above one, except you can
  show an image on the screen. Don't ask what it is for, IDK!

  - `inputs!`: a macro that provides an easier API to call both
    `get_multiple_input` && `get_multiple_input_picture`

# Features
1. All UI elements are configurable and can be repositioned in the terminal.
2. This crate only uses `crossterm` and `unicode_width`.
3. IDK, fast.

# Code example
## 1. Input like using python:
```rust
use tamettui::get_input;

let name = get_input("What is your name? ").unwrap_or("Guest".to_string());
println!("Hello, {name}!");
```

## 2. Easy to edit text bar for user:
```rust
use tamettui::{EnterResult, TextBarOutfit, get_input_text_bar};

let outfit = TextBarOutfit::default();
if let EnterResult::OkEnter(age) = get_input_text_bar(&outfit, 1, 1, None) {
    println!("Age: {age}");
}
```

## 3. For fixed question don't want user typo:
```rust
use tamettui::{EnterResult, MenuOutfit, menu};

let outfit = MenuOutfit {
    title: "Pick a theme color:".to_string(),
    ..MenuOutfit::default()
};

let colors = vec!["pink", "white", "black", "blue"];
if let EnterResult::OkEnter(choice) = menu(&outfit, &colors, 5, 5) {
    println!("Selected: {choice}");
}
```

## 4. Get multiple answers:
```rust
use crossterm::event::KeyCode;
use tamettui::{EnterResult, MenuOutfit, QuestionDetail, TextBarOutfit, inputs};

let text_outfit = TextBarOutfit::default();
let menu_outfit = MenuOutfit::default();

let mut id = QuestionDetail::new_typing(
    "Staff ID > ",
    &text_outfit,

    |id| !id.is_empty() && id.parse::<i16>().is_ok(),
    "ID Can't be Empty and Must be Digits!",
);

let mut name = QuestionDetail::new_typing(
    "Staff Name > ",
    &text_outfit,

    |n| !n.is_empty() && n.parse::<f32>().is_err(),
    "Name Can't be Empty!",
);

let mut gender = QuestionDetail::new_menu(
    "Gender > ",
    &menu_outfit,
    &["Male", "Female", "Other", "N/A"],
);

// Use `inputs!(KeyCode::Esc, &pic; id, name, gender)` if you want to display an image alongside the form
if let EnterResult::OkEnter(()) = inputs!(KeyCode::Esc; id, name, gender) {
    println!("Submitted: {id}, {name}, {gender}");
}
```

> - Click [Here](examples/demo.rs) for more examples.
> - Run `cargo run --example demo` to try all features interactively!
# Showcase (get_multiple_input)(picture version)
## Text Bar (default):
![Text Bar](https://github.com/tamettu/tamettui/blob/main/show_text_bar.png?raw=true)
## Menu (default)
![Menu](https://github.com/tamettu/tamettui/blob/main/show_menu.png?raw=true)
## Video
![Text Bar](https://github.com/tamettu/tamettui/blob/main/show_bar.gif?raw=true)
![Menu](https://github.com/tamettu/tamettui/blob/main/show_menu.gif?raw=true)
