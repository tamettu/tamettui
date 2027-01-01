macro_rules! chain_creator {
    ($($value_name:ident: $type:ty),+$(,)?) => {
        $(
            pub fn $value_name(mut self, $value_name: $type) -> Self {
                self.$value_name = $value_name;
                self
            }
        )*
    };
}
/// Use this when the error message depends on the validation rule itself rather than user input
/// # Examples
/// ```no_run
/// # use tamettui::{QuestionDetail, TextBarOutfit, req};
/// let mut something = QuestionDetail::new_typing("A thing > ", TextBarOutfit::default())
///     .with_require(req!(
///     |n| n.trim().parse::<f32>().is_err(),
///     "This thing can't be numbers!",
///     ));
/// ```
#[macro_export]
macro_rules! req {
    ($req:expr, $err_msg:expr $(,)?) => {{
        fn check<F: Fn(&str) -> bool>(f: F) -> F {
            f
        }
        let check = check($req);
        let msg = ::std::string::String::from($err_msg);
        move |s: &str| -> ::std::result::Result<(), ::std::string::String> {
            if check(s) { Ok(()) } else { Err(msg.clone()) }
        }
    }};
}
#[doc(hidden)]
#[macro_export]
macro_rules! to_form {
    ($($item:ident),+$(,)?) => {
        [$((&mut $item).into()),+]
    };
}
/// Wraps all mutable `QuestionDetail` variables into a `&mut [&mut QuestionDetail]` and calls [`get_multiple_input`]
/// # Examples
/// ```no_run
/// # use tamettui::{KeyCode::Esc, QuestionDetail, TextBarOutfit, EnterResult, inputs};
/// let tbo = TextBarOutfit::default();
/// let mut dummy1 = QuestionDetail::new_typing("dummy > ",tbo);
/// let mut dummy2 = QuestionDetail::new_typing("dummy > ",tbo);
/// let mut dummy3 = QuestionDetail::new_typing("dummy > ",tbo);
///
/// let result: EnterResult<()> = inputs!(Esc, dummy1, dummy2, dummy3,);
/// ```
#[macro_export]
macro_rules! inputs {
    ($quit_key:expr, $($item:ident),+$(,)?) => {{
        $crate::get_multiple_input(
            $quit_key,
            &mut $crate::to_form!($($item),+)
        )
    }};
}
/// Wraps all mutable `QuestionDetail` variables into a `&mut [&mut QuestionDetail]` and calls [`get_multiple_input_picture`]
/// # Examples
/// ```no_run
/// # use tamettui::{KeyCode::Esc, Picture, QuestionDetail, TextBarOutfit, EnterResult, inputspic};
/// let tbo = TextBarOutfit::default();
/// let pic = Picture::new(
///     "here should put the base64 of the picture(no \\n)",
///     5,
///     5,
///     20,
/// );
///
/// let mut dummy1 = QuestionDetail::new_typing("dummy > ",tbo);
/// let mut dummy2 = QuestionDetail::new_typing("dummy > ",tbo);
/// let mut dummy3 = QuestionDetail::new_typing("dummy > ",tbo);
///
/// let result: EnterResult<()> = inputspic!(Esc, &pic, dummy1, dummy2, dummy3,);
/// ```
#[macro_export]
macro_rules! inputspic {
    ($quit_key:expr, $picture:expr, $($item:ident),+$(,)?) =>{{
        $crate::get_multiple_input_picture(
            $quit_key,
            $picture,
            &mut $crate::to_form!($($item),+)
        )
    }};
}
/// Wraps all mutable `QuestionDetail` variables into a `&mut [&mut QuestionDetail]` and calls [`get_multiple_input_fixed_size`]
/// # Examples
/// ```no_run
/// # use tamettui::{KeyCode::Esc, QuestionDetail, TextBarOutfit, MenuOutfit, EnterResult, inputs_fixed};
/// let tbo = TextBarOutfit::default();
/// let mo = MenuOutfit::default();
/// let max_height = 7;
/// let max_width = 20;
///
/// let mut dummy1 = QuestionDetail::new_typing("dummy > ",tbo);
/// let mut dummy2 = QuestionDetail::new_typing("dummy > ",tbo);
/// let mut dummy3 = QuestionDetail::new_typing("dummy > ",tbo);
///
/// let result: EnterResult<()> = inputs_fixed!(Esc, max_height, max_width, mo, dummy1, dummy2, dummy3,);
/// ```
#[macro_export]
macro_rules! inputs_fixed {
    ($quit_key:expr, $h:expr, $c:expr, $menu_outfit:expr, $($item:ident),+$(,)?) => {{
        $crate::get_multiple_input_fixed_size(
            $quit_key,
            &mut $crate::to_form!($($item),+),
            $h,
            $c,
            $menu_outfit
        )
    }};
}
/// Wraps all mutable `QuestionDetail` variables into a `&mut [&mut QuestionDetail]` and calls [`get_multiple_input_picture_fixed_size`]
/// # Examples
/// ```no_run
/// # use tamettui::{KeyCode::Esc, Picture, QuestionDetail, TextBarOutfit, MenuOutfit, EnterResult, inputspic_fixed};
/// let tbo = TextBarOutfit::default();
/// let mo = MenuOutfit::default();
/// let max_height = 7;
/// let max_width = 20;
/// let pic = Picture::new(
///     "here should put the base64 of the picture(no \\n)",
///     5,
///     5,
///     20,
/// );
///
/// let mut dummy1 = QuestionDetail::new_typing("dummy > ",tbo);
/// let mut dummy2 = QuestionDetail::new_typing("dummy > ",tbo);
/// let mut dummy3 = QuestionDetail::new_typing("dummy > ",tbo);
///
/// let result: EnterResult<()> = inputspic_fixed!(Esc, &pic, max_height, max_width, mo, dummy1, dummy2, dummy3,);
/// ```
#[macro_export]
macro_rules! inputspic_fixed {
    ($quit_key:expr, $picture:expr, $h:expr, $c:expr, $menu_outfit:expr, $($item:ident),+$(,)?) =>{{
        $crate::get_multiple_input_picture_fixed_size(
            $quit_key,
            $picture,
            &mut $crate::to_form!($($item),+),
            $h,
            $c,
            $menu_outfit)
    }};
}
