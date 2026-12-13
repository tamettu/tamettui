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

# Features
1. All UI elements are configurable and can be repositioned in the terminal.
2. This crate only uses `crossterm` and `unicode_width`.
3. IDK, fast.

# Code example
## get input:
```rust
use tamettui::get_input;

let name = get_input("What is your name? ").unwrap_or("Guest".to_string());
println!("Hello, {name}!");
```

## menu:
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

## Get Multiple Ans
```rust
use crossterm::event::KeyCode;
use tamettui::{EnterResult, QuestionDetail, TextBarOutfit, get_multiple_input};

let outfit = TextBarOutfit::default();

let id = QuestionDetail::new_typing(
    "Staff ID > ",
    &outfit,

    |id| !id.is_empty() && id.parse::<i16>().is_ok(),
    "ID Can't be Empty and Must be Digits!",
);
let name = QuestionDetail::new_typing(
    "Staff Name > ",
    &outfit,

    |n| !n.is_empty() && n.parse::<f32>().is_err(),
    "Name Can't be Empty!",
);

if let EnterResult::OkEnter(answers) = get_multiple_input(&mut vec![id, name], KeyCode::Esc) {
    println!("Submitted: {}", answers.join(", "));
}
```
## menu:
```
use tamettui::EnterResult;
use tamettui::{MenuOutfit, RawGuard, menu};

let outfit = MenuOutfit {
title: "Pick a theme color:".to_string(),
..MenuOutfit::default()
}

let colors = vec!["pink", "white", "black", "blue"];
if let OkEnter(choice) = menu(&outfit, &colors, 5, 5) {
    println!("Selected: {choice}");
}
```
## Get Multiple Ans
```
use crossterm::event::KeyCode;
use tamettui::get_input::EnterResult;
use tamettui::{QuestionDetail, RawGuard, TextBarOutfit, get_multiple_input};

let outfit = TextBarOutfit::default();

let id = QuestionDetail::new_typing(
    "Staff ID > ",
    &outfit,
    |id| !id.is_empty() && id.parse::<i16>().is_ok(),
    "ID Can't be Empty and Must be Digits!"
);
let name = QuestionDetail::new_typing(
    "Staff Name > ",
    &outfit,
    |n| !n.is_empty() && n.parse::<f32>().is_err(),
    "Name Can't be Empty!"
);

if let OkEnter(answers) = get_multiple_input(&mut vec![id, name], KeyCode::Esc) {
    println!("Submitted: {}", answers.join(", "));
}
```
> - Click [Here](examples/demo.rs) for more examples.
> - Run `cargo run --example demo` to try all features interactively!
# Showcase (get_multiple_input)
## Text Bar (default):
![Text Bar](https://github.com/tamettu/tamettui/blob/main/show_text_bar.png?raw=true)
## Menu (default)
![Menu](https://github.com/tamettu/tamettui/blob/main/show_menu.png?raw=true)
## Video
![Text Bar](https://github.com/tamettu/tamettui/blob/main/show_bar.gif?raw=true)
![Menu](https://github.com/tamettu/tamettui/blob/main/show_menu.gif?raw=true)
