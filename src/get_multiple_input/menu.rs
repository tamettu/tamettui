use std::{borrow::Cow, rc::Rc};

use crate::{
    EnterResult::{self, OkEnter},
    MenuOutfit, QuestionDetail, TextBarOutfit,
    get_multiple_input::{
        EnterRequire, MultipleChoiceDetail, QuestionDetailShortLive,
        SearchMode::{NoSearch, WithCustomSearch, WithSearch},
        SpecialOptionCallFn,
    },
    menu, menu_with_custom_search, menu_with_search,
};

// [Mutiple Choice]
impl<'a> QuestionDetail<'a, MultipleChoiceDetail<'a>> {
    /// Creates Multiple-choice Question
    ///
    /// # Panics
    ///
    /// Panics when choies is empty
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use tamettui::{QuestionDetail, MenuOutfit, TextBarOutfit, get_input_text_bar};
    ///
    /// let mo = MenuOutfit::default();
    /// let tbo = TextBarOutfit::default();
    /// let genders = ["Male", "Female", "Other", "N/A"];
    /// let mut gender = QuestionDetail::new_menu(
    ///     "Please choose your gender (try 'Other'!) ",
    ///      MenuOutfit::witchspring_r(),
    ///     &["Male", "Female", "Other", "N/A"],
    /// )
    /// .menu_outfit(mo) // here is just show it can do this. doesnt mean you must do this
    /// .choices(&genders) // same as above
    /// .on_select("Other", |h, c| {
    ///     get_input_text_bar(tbo, h, c, None)
    /// })
    /// .with_custom_search(tbo);
    /// ```
    pub fn new_menu(hint: &'a str, menu_outfit: MenuOutfit<'a>, choices: &'a [&'a str]) -> Self {
        if choices.is_empty() {
            panic!(
                "\x1b[31m[Err in .new_menu()]\x1b[0m: \
                choices can not be empty"
            );
        }
        let enter_require = MultipleChoiceDetail {
            menu_outfit,
            choices,
            special_options: Vec::new(),
            search_mode: NoSearch,
        };
        QuestionDetail {
            enter_require,
            hint: Cow::Borrowed(hint),
            curr_input: String::new(),
        }
    }
    /// Changes the `menu_outfit` of the mc question and returns Self
    ///
    /// For more detail, please proceed to [`QuestionDetail::new_menu`]
    pub fn menu_outfit(mut self, menu_outfit: MenuOutfit<'a>) -> Self {
        self.enter_require.menu_outfit = menu_outfit;
        self
    }
    /// Changes the choices of the multiple-choice question
    ///
    /// For more detail, please proceed to [`QuestionDetail::new_menu`]
    pub fn choices(mut self, choices: &'a [&'a str]) -> Self {
        self.enter_require.choices = choices;
        self
    }
    /// Marks the special option by the `option's text` and run custom fn
    ///
    /// # Panics
    ///
    /// Panics when menu options do not include option.
    ///  
    /// For more detail, please proceed to [`QuestionDetail::new_menu`]
    pub fn on_select<F>(mut self, option: &'a str, action: F) -> Self
    where
        F: Fn(u16, u16) -> EnterResult<String> + 'a,
    {
        self.enter_require
            .special_options
            .push(SpecialOptionCallFn {
                option_idx: self
                    .enter_require
                    .choices
                    .iter()
                    .rposition(|&t| t == option)
                    .unwrap_or_else(|| {
                        panic!(
                            "\x1b[31m[Err In .on_select()]\x1b[0m \
                             Options: {:?} does not include Option: [{}]",
                            self.enter_require.choices, option
                        )
                    }),
                call_when_match: Rc::new(action),
            });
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
        F: Fn(u16, u16) -> EnterResult<String> + 'a,
    {
        if self.enter_require.choices.len() <= idx {
            panic!(
                "\x1b[31m[Err In .on_select_idx()]\x1b[0m index: [{}] is out of the max menu index: [{}]",
                idx,
                self.enter_require.choices.len().saturating_sub(1)
            );
        }
        self.enter_require
            .special_options
            .push(SpecialOptionCallFn {
                option_idx: idx,
                call_when_match: Rc::new(action),
            });

        self
    }
    /// Expands search feature for menu
    pub fn with_search(mut self) -> Self {
        self.enter_require.search_mode = WithSearch;
        self
    }
    /// Same as [`with_search`], but allow to customizing the search bar outfit
    pub fn with_custom_search(mut self, search_bar_outfit: TextBarOutfit<'a>) -> Self {
        self.enter_require.search_mode = WithCustomSearch(search_bar_outfit);
        self
    }
}
impl<'a, 'b> From<&'b mut QuestionDetail<'a, MultipleChoiceDetail<'a>>>
    for QuestionDetailShortLive<'a, 'b>
{
    fn from(q: &'b mut QuestionDetail<'a, MultipleChoiceDetail<'a>>) -> Self {
        QuestionDetailShortLive {
            hint: Cow::Borrowed(&q.hint),
            curr_input: &mut q.curr_input,
            enter_require: EnterRequire::MultipleChoice(&mut q.enter_require),
        }
    }
}
impl<'a, 'b> QuestionDetail<'a, EnterRequire<'a, 'b>> {
    pub(super) fn get_mc(
        mc_data: &MultipleChoiceDetail<'a>,
        h: u16,
        c: u16,
    ) -> EnterResult<String> {
        let result = match mc_data.search_mode {
            NoSearch => menu(mc_data.menu_outfit, mc_data.choices, h, c, ""),
            WithSearch => {
                menu_with_search(mc_data.menu_outfit, mc_data.choices, h, c, &String::new())
            }
            WithCustomSearch(search_bar) => menu_with_custom_search(
                mc_data.menu_outfit,
                mc_data.choices,
                h,
                c,
                &String::new(),
                search_bar,
            ),
        };
        result.and_then(|idx| {
            for special_option in &mc_data.special_options {
                if special_option.option_idx == idx {
                    return (special_option.call_when_match)(h, c);
                }
            }
            OkEnter(mc_data.choices[idx].into())
        })
    }
}
