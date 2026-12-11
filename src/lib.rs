pub mod get_input;
pub mod get_multiple_input;
pub mod menu;

pub use get_input::{RawGuard, TextBarOutfit, get_input, get_input_text_bar, get_key};
pub use get_multiple_input::{
    EnterRequire, MultipleChoiceDetial, Picture, QuestionDetail, TypingDetail, get_multiple_input,
    get_multiple_input_picture,
};
pub use menu::{MenuOutFit, menu};
