use std::{
    borrow::Cow,
    ops::{Bound, RangeBounds},
};

use crate::{
    EnterResult::{self, InvalidEnter, OkEnter},
    MenuOutfit, QuestionDetail,
    get_multiple_input::{EnterRequire, MultiSelectDetail, SearchMode::NoSearch},
    multi_select,
};

// [Multi Select]
impl<'a> QuestionDetail<'a, MultiSelectDetail<'a>> {
    pub fn new_multi_select(
        hint: &'a str,
        menu_outfit: MenuOutfit<'a>,
        choices: &'a [&'a str],
    ) -> Self {
        QuestionDetail {
            enter_require: MultiSelectDetail {
                menu_outfit,
                choices,
                select_limit: (Bound::Unbounded, Bound::Unbounded),
                conflicts: Vec::new(),
                curr_selected: Vec::new(),
                search_mode: NoSearch,
            },
            hint: Cow::Borrowed(hint),
            curr_input: String::new(),
        }
    }
    pub fn with_require_qty<R: RangeBounds<usize>>(mut self, select_limit: R) -> Self {
        self.enter_require.select_limit = (
            select_limit.start_bound().cloned(),
            select_limit.end_bound().cloned(),
        );

        self
    }
    pub fn with_require_conflict(mut self, key_option: usize, value_options: &[usize]) -> Self {
        self.enter_require
            .conflicts
            .push((key_option, value_options.to_vec()));
        self
    }
    pub(super) fn get_multi_select(&mut self, h: u16, c: u16) -> EnterResult<String> {
        multi_select(
            self.enter_require.menu_outfit,
            &self.enter_require.choices,
            h,
            c,
            "",
            &self.enter_require.select_limit,
            Some(&self.enter_require.curr_selected),
        )
        .and_then(|answers| {
            for (k, vs) in self.enter_require.conflicts.iter() {
                if answers.contains(k) && answers.iter().any(|a| vs.contains(a)) {
                    return InvalidEnter(format!(
                        "Can't select:  {:?}\
                                \r\nwhile selected: {}",
                        vs.iter()
                            .map(|&idx| self.enter_require.choices[idx])
                            .collect::<Vec<&str>>(),
                        self.enter_require.choices[*k]
                    ));
                }
            }
            self.enter_require.curr_selected = answers;
            OkEnter("Selected".to_string())
        })
    }
    pub fn multi_select_answer(&self) -> &[usize] {
        &self.enter_require.curr_selected
    }
}
impl<'a> From<QuestionDetail<'a, MultiSelectDetail<'a>>> for QuestionDetail<'a, EnterRequire<'a>> {
    fn from(q: QuestionDetail<'a, MultiSelectDetail<'a>>) -> Self {
        QuestionDetail {
            hint: q.hint,
            curr_input: q.curr_input,
            enter_require: EnterRequire::MultiSelect(q.enter_require),
        }
    }
}
