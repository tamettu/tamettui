macro_rules! chain_creator {
    ($($value_name:ident: $type:ty),*$(,)?) => {
        $(
            pub fn $value_name(mut self, $value_name: $type) -> Self{
            self.$value_name = $value_name;
            self
            }
        )*
    };
}

pub mod box_case;
pub mod color;
pub mod get_input;
pub mod get_multiple_input;
pub mod menu;
pub use box_case::BoxCaseOutfit;
pub use color::Color;
pub use get_input::{
    EnterResult, TextBarOutfit, get_input, get_input_text_bar, get_key, get_one_input_text_bar,
};
pub use get_multiple_input::{
    Picture, QuestionDetail, get_multiple_input, get_multiple_input_fixed_size,
    get_multiple_input_picture, get_multiple_input_picture_fixed_size,
};
pub use menu::{MenuOutfit, menu};
