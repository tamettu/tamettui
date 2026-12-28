use std::{borrow::Cow, rc::Rc};

use crate::{
    EnterResult::{self, OkEnter},
    MenuOutfit, QuestionDetail,
    get_multiple_input::{
        EnterRequire::{self, MultipleChoice},
        MultipleChoiceDetail, SpecialOptionCallFn,
    },
    menu,
};

// [Mutiple Choice]
impl<'a> QuestionDetail<'a> {
    /// Creates Multiple-choice Quesetion
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use tamettui::{QuestionDetail, MenuOutfit, TextBarOutfit};
    ///
    /// let mo = MenuOutfit::default();
    /// let tbo = TextBarOutfit::default();
    /// let genders = ["Male", "Female", "Other", "N/A"];
    /// let mut gender = QuestionDetail::new_menu(
    /// "Please choose your gender (try 'Other'!) ",
    ///  MenuOutfit::witchspring_r(),
    /// &["Male", "Female", "Other", "N/A"],
    /// )
    /// .menu_outfit(mo)
    /// .choices(&genders)
    /// .on_select("Other", |h, c| {
    /// get_input_text_bar(tbo, h, c, None)
    /// });
    /// ```
    pub fn new_menu(hint: &'a str, menu_outfit: MenuOutfit<'a>, choices: &'a [&'a str]) -> Self {
        let enter_require = EnterRequire::new_menu(menu_outfit, choices);
        QuestionDetail {
            enter_require,
            hint: Cow::Borrowed(hint),
            curr_input: String::new(),
        }
    }
    /// Changes the `menu_outfit` of the mc question and return Self
    ///
    /// For more detail, please proceed to [`QuestionDetail::new_menu`]
    pub fn menu_outfit(mut self, menu_outfit: MenuOutfit<'a>) -> Self {
        if let MultipleChoice(mc) = &mut self.enter_require {
            mc.menu_outfit = menu_outfit
        }
        self
    }
    /// Changes the choices of the multiple-choice question
    ///
    /// For more detail, please proceed to [`QuestionDetail::new_menu`]
    pub fn choices(mut self, choices: &'a [&'a str]) -> Self {
        if let MultipleChoice(mc) = &mut self.enter_require {
            mc.choices = choices
        }
        self
    }
    /// Marks the special option by the `option's text` and run custom fn
    ///
    /// # Panics
    ///
    /// panics when menu options does not include option.
    ///  
    /// For more detail, please proceed to [`QuestionDetail::new_menu`]
    pub fn on_select<F>(mut self, option: &'a str, action: F) -> Self
    where
        F: Fn(u16, u16) -> EnterResult<String> + 'static,
    {
        if let MultipleChoice(mc) = &mut self.enter_require {
            mc.special_options.push(SpecialOptionCallFn {
                option_idx: mc
                    .choices
                    .iter()
                    .rposition(|&t| t == option)
                    .unwrap_or_else(|| {
                        panic!(
                            "\x1b[31m[Err In .on_select()]\x1b[0m \
                             Options: {:?} does not include Option: [{}]",
                            mc.choices, option
                        )
                    }),
                call_when_match: Rc::new(action),
            })
        }
        self
    }
    /// Same as [`QuestionDetail::on_select`], but marks the special option by the `option's index`.
    ///
    /// # Panics
    ///
    /// panics when menu idx out of menu options index
    ///
    /// not recommend to use idx unless you are smart python coder.
    pub fn on_select_idx<F>(mut self, idx: usize, action: F) -> Self
    where
        F: Fn(u16, u16) -> EnterResult<String> + 'static,
    {
        if let MultipleChoice(mc) = &mut self.enter_require {
            if mc.choices.len() <= idx {
                panic!(
                    "\x1b[31m[Err In .on_select_idx()]\x1b[0m index: [{}] is out of the max menu index: [{}]",
                    idx,
                    mc.choices.len().saturating_sub(1)
                );
            }
            mc.special_options.push(SpecialOptionCallFn {
                option_idx: idx,
                call_when_match: Rc::new(action),
            });
        }
        self
    }
    pub(super) fn get_mc(
        mc_data: &MultipleChoiceDetail<'a>,
        h: u16,
        c: u16,
    ) -> EnterResult<String> {
        menu(mc_data.menu_outfit, mc_data.choices, h, c, "").and_then(|idx| {
            for special_option in &mc_data.special_options {
                if special_option.option_idx == idx {
                    return (special_option.call_when_match)(h, c);
                }
            }
            OkEnter(mc_data.choices[idx].into())
        })
    }
}
