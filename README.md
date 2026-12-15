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

## 2. Easy to edit text bar for user (with optional `BoxCaseOutfit` border):
```rust
use tamettui::{BoxCaseOutfit, EnterResult, TextBarOutfit, get_input_text_bar};

let outfit = TextBarOutfit::default().bar_case(Some(BoxCaseOutfit::default()));

if let EnterResult::OkEnter(age) = get_input_text_bar(&outfit, 2, 2, None) {
    println!("Age: {age}");
}
```

## 3. For fixed question don't want user typo (using a built-in TrueColor theme):
```rust
use tamettui::{EnterResult, MenuOutfit, menu};

let outfit = MenuOutfit::sophia_butterfly_theme_holy_beautiful_character_ah()
    .title("Pick a theme color:");

let colors = vec!["pink", "white", "black", "blue"];
if let EnterResult::OkEnter(choice) = menu(&outfit, &colors, 5, 5) {
    println!("Selected: {choice}");
}
```

## 4. Get multiple answers (with nested follow-up when "Other" is chosen):
```rust
use crossterm::event::KeyCode;
use tamettui::{
    BoxCaseOutfit, EnterResult, MenuOutfit, QuestionDetail, TextBarOutfit, get_input_text_bar,
    inputs,
};

let text_outfit = TextBarOutfit::default().bar_case(Some(BoxCaseOutfit::default()));
let menu_outfit = MenuOutfit::sophia_butterfly_theme_holy_beautiful_character_ah();

let mut id = QuestionDetail::new_typing("Staff ID > ", &text_outfit).with_require(

    |id| !id.is_empty() && id.parse::<i16>().is_ok(),
    "ID Can't be Empty and Must be Digits!",
);

let mut name = QuestionDetail::new_typing("Staff Name > ", &text_outfit).with_require(

    |n| !n.is_empty() && n.parse::<f32>().is_err(),
    "Name Can't be Empty!",
);

let mut gender = QuestionDetail::new_menu(
    "Gender > ",
    &menu_outfit,
    &["Male", "Female", "Other", "N/A"],
)
.with_special("Other", |h, c| {
    let custom_bar = TextBarOutfit::default()
        .bar_length(14)
        .bar_case(Some(BoxCaseOutfit::double_lines()));
    get_input_text_bar(&custom_bar, h, c, None)
});

// Use `inputs!(KeyCode::Esc, &pic; id, name, gender)` if you want to display an image alongside the form
if let EnterResult::OkEnter(()) = inputs!(KeyCode::Esc; id, name, gender) {
    println!("Submitted: {id}, {name}, {gender}");
}
```
> - Click [Here](examples/demo.rs) for more examples.

# Fns Explain 
## get_input
  - `get_input`: gets user input like Python's `input()`
   
  - `get_input_text_bar`: gets user input within a fixed-width bar
  that allows easy text editing (and looks fancier)
  
  - `get_one_input_text_bar`: same as above fn but will return once get a char
for something like ime idk you think how to use it yourselves.

  - `get_key`: captures a user key press

  - `TextBarOutfit`:
    * the clothes for `get_input_text_bar` and `get_one_input_text_bar`
    * support chain method like `let a_bar = TextBarOutfit::default().bar_case(Some(BoxCaseOutfit::default().vec("┃")))`
## menu
  - `menu`:
    * shows a fancy menu that limits user input
    * provide over 20 menu theme for you guys to use. no thanks no thanks.

  - `MenuOutfit`:
    * the clothes for menu
    * all values can use chain to config like
    `menu = MenuOutfit::holy_this_is_exactly_waht_i_mean_cyber_punk_2077_theme().title("Please Select Your Gender");`
## get_multiple_input
  - `get_multiple_input`: takes a list of questions,
  shows all questions automatically, and supports typing or
  multiple-choice options to let users input more conveniently.

  - `get_multiple_input_picture`: same as the above one, except you can
  show an image on the screen. Don't ask what it is for, IDK!

  - `get_multiple_input_fixed_size`(and its picture version):
    * same as above but user can limit the max height and width.
    * if over height, split the question to other page and use menu to choice page.
    * if over width the question will auto add a \n and go to other line.
  
  - `inputs!`,`inputspic`,: a macro that provides an easier API to call both
    `get_multiple_input` and `get_multiple_input_picture`

  - `inputs_resize`,`inputspic_resize`: same as above la, you know ga la.
    but this time is call `get_multiple_fixed_size` and its picture version.
    
  - `QuestionDetail::clear_curr_input`:
    * remove curr_input when maybe you want to ues same
    * suppoet chain method like `id = id.with_empty_input().hint("Please Enter your ID");``
    * or `let gender = QuestionDetail::new_menu(bababa).with_special(bababa, bababa);``
question but dont need to old ans. very useful ga, try it try it. also send me star pls.

  - `call_when_special`: a fn inside `QuestionDetail::new_menu(...).with_special(...)` that can config my user and run it when it match the specific option.
 like gender if selected other user can config `call_when_special` to summon a textbar to let them enter their gender. (lets get sticky.... rusty)
## box_case_outfit
  - `BoxCaseOutfit`:
    * provide a box case for both MenuOutfit and TextBarOutfit
    * and provide many different theme that user can choice one that click all of their `boxes`
## color
  - `Color`: a enum that provide 5 options
      * Ansi(u8) for all ansi default color
      
      * Front256(u8) for all color in range 255
      
      * Background256(u8) same as above one but it is at background
      
      * FrontRgb(u8,u8,u8) for all color in rgb you get it right.
      
      * BackgroundRgb(u8,u8,u8) no need explain la, same ah same ah but backgruond
    

