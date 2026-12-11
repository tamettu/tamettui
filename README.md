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

# Showcase (get_multiple_input)
## Text Bar (default):
![Text Bar](https://github.com/tamettu/tamettui/blob/main/show_text_bar.png?raw=true)
## Menu (default)
![Menu](https://github.com/tamettu/tamettui/blob/main/show_menu.png?raw=true)
## Video
![Text Bar](https://github.com/tamettu/tamettui/blob/main/show_bar.gif?raw=true)
![Menu](https://github.com/tamettu/tamettui/blob/main/show_menu.gif?raw=true)
