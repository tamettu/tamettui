use std::{borrow::Cow, ops::RangeBounds};

use crate::{
    EnterResult::{self, InvalidEnter, OkEnter},
    MenuOutfit, QuestionDetail,
    get_multiple_input::{
        EnterRequire::{self, MultiSelect},
        MultiSelectDetail,
    },
    multi_select,
};

// [Multi Select]
impl<'a> QuestionDetail<'a> {
    pub fn new_multi_select(
        hint: &'a str,
        menu_outfit: MenuOutfit<'a>,
        choices: &'a [&'a str],
    ) -> Self {
        QuestionDetail {
            enter_require: EnterRequire::new_multi_select(menu_outfit, choices),
            hint: Cow::Borrowed(hint),
            curr_input: String::new(),
        }
    }
    pub fn with_require_qty<R: RangeBounds<usize>>(mut self, select_limit: R) -> Self {
        if let MultiSelect(ms) = &mut self.enter_require {
            ms.select_limit = (
                select_limit.start_bound().cloned(),
                select_limit.end_bound().cloned(),
            )
        }
        self
    }
    pub fn with_require_conflict(mut self, key_option: usize, value_options: &[usize]) -> Self {
        if let MultiSelect(ms) = &mut self.enter_require {
            ms.conflicts.push((key_option, value_options.to_vec()))
        }
        self
    }
    pub(super) fn get_multi_select(
        multi_select_data: &mut MultiSelectDetail<'a>,
        h: u16,
        c: u16,
    ) -> EnterResult<String> {
        multi_select(
            multi_select_data.menu_outfit,
            &multi_select_data.choices,
            h,
            c,
            "",
            &multi_select_data.select_limit,
            Some(&multi_select_data.curr_input),
        )
        .and_then(|answers| {
            for (k, vs) in multi_select_data.conflicts.iter() {
                if answers.contains(k) && answers.iter().any(|a| vs.contains(a)) {
                    return InvalidEnter(format!(
                        "Can't select:  {:?}\
                                \r\nwhile selected: {}",
                        vs.iter()
                            .map(|&idx| multi_select_data.choices[idx])
                            .collect::<Vec<&str>>(),
                        multi_select_data.choices[*k]
                    ));
                }
            }
            multi_select_data.curr_input = answers;
            OkEnter("Selected".to_string())
        })
    }
    pub fn multi_select_answer(&self) -> Option<&[usize]> {
        if let MultiSelect(ms) = &self.enter_require {
            Some(&ms.curr_input)
        } else {
            None
        }
    }
}
