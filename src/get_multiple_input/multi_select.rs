use std::{
    borrow::Cow,
    ops::{Bound, RangeBounds},
};

use crate::{
    EnterResult::{self, InvalidEnter, OkEnter},
    MenuOutfit, QuestionDetail, TextBarOutfit,
    get_multiple_input::{
        EnterRequire, MultiSelectDetail, QuestionDetailShortLive,
        SearchMode::{NoSearch, WithCustomSearch, WithSearch},
    },
    multi_select,
};

// [Multi Select]
impl<'a> QuestionDetail<'a, MultiSelectDetail<'a>> {
    /// Creates a multi-select question.
    ///
    /// # Panics
    ///
    /// Panics when `choices` is empty.
    ///
    /// # Examples
    ///
    /// ```no_run
    /// use tamettui::{MenuOutfit, QuestionDetail, TextBarOutfit};
    ///
    /// let tbo = TextBarOutfit::default();
    /// let work_traffics = ["private car", "bus", "subway", "boat", "work from home"];
    /// let mut commute = QuestionDetail::new_multi_select(
    ///     "Please select the mode(s) of commute you usually take.",
    ///     MenuOutfit::witchspring_r(),
    ///     &work_traffics,
    /// )
    /// .with_require_conflict(
    ///     work_traffics.len() - 1,
    ///     &(0..work_traffics.len() - 1).collect::<Vec<usize>>(),
    /// )
    /// .with_require_qty(1..)
    /// .with_search()
    /// .with_custom_search(tbo); // No need to call `.with_search()` before `.with_custom_search_bar()`.
    /// ```
    pub fn new_multi_select(
        hint: &'a str,
        menu_outfit: MenuOutfit<'a>,
        choices: &'a [&'a str],
    ) -> Self {
        if choices.is_empty() {
            panic!("\x1b[31m[Err in .new_multi_select()]\x1b[0m: choices can't be empty");
        }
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
    /// Limits the selectable quantity of options.
    ///
    /// # Panics
    /// * Panics when the minimum limit is larger than the total quantity of options.
    /// * Panics when the maximum limit is smaller than the minimum limit (or invalid, such as `..0`).
    ///
    /// For more details, please proceed to [`QuestionDetail::new_multi_select`].
    pub fn with_require_qty<R: RangeBounds<usize>>(mut self, select_limit: R) -> Self {
        let min_range = match select_limit.start_bound() {
            Bound::Included(&a) => a,
            Bound::Excluded(&a) => a.strict_add(1),
            _ => 0,
        };
        if min_range > self.enter_require.choices.len() {
            panic!(
                "\x1b[31m[Err in .with_require_qty]\x1b[0m: \
                min limit: {} can not larger than max options qty: {}",
                min_range,
                self.enter_require.choices.len()
            );
        }
        let max_range = match select_limit.end_bound() {
            Bound::Included(&a) => a,
            Bound::Excluded(&a) => a.saturating_sub(1),
            _ => usize::MAX,
        };
        if min_range > max_range || max_range == 0 {
            panic!(
                "\x1b[31mErr in .with_require_qty]\x1b[0m: \
                max limit: {} can not be zero or \
                smaller than min limit: {}",
                max_range, min_range
            );
        }
        self.enter_require.select_limit = (
            select_limit.start_bound().cloned(),
            select_limit.end_bound().cloned(),
        );

        self
    }
    /// Disables selecting any of the `value_option_idxs` while `key_option_idx` is selected.
    ///
    /// # Panics
    /// * Panics when `value_option_idxs` is empty.
    /// * Panics when `key_option_idx` or any index in `value_option_idxs` is out of bounds.
    /// * Panics when `value_option_idxs` contains `key_option_idx` (self-conflict).
    ///
    /// For more details, please proceed to [`QuestionDetail::new_multi_select`].
    pub fn with_require_conflict(
        mut self,
        key_option_idx: usize,
        value_option_idxs: &[usize],
    ) -> Self {
        if value_option_idxs.is_empty() {
            panic!(
                "\x1b[31m[Err in .with_require_conflict]\x1b[0m: \
                value option idxs can not be empty"
            );
        }
        let options_len = self.enter_require.choices.len();
        if key_option_idx >= options_len {
            panic!(
                "\x1b[31m[Err in .with_require_conflict]\x1b[0m: \
                key option idx: {} is out of the max index: {}",
                key_option_idx,
                options_len - 1
            );
        }
        if value_option_idxs.contains(&key_option_idx) {
            panic!(
                "\x1b[31m[Err in .with_require_conflict]\x1b[0m: \
                value option idxs: {:?} can not include key option idx: {}",
                value_option_idxs, key_option_idx,
            );
        }
        if value_option_idxs.iter().any(|&idx| idx >= options_len) {
            panic!(
                "\x1b[31m[Err in .with_require_conflict]\x1b[0m: \
                one / some value option idx(s): {:?} \
                is(are) out of the max index: {}",
                value_option_idxs,
                options_len - 1,
            );
        }
        self.enter_require
            .conflicts
            .push((key_option_idx, value_option_idxs.to_vec()));
        self
    }
    /// Returns the idxs of the options that user selected.
    pub fn multi_select_answer(&self) -> &[usize] {
        &self.enter_require.curr_selected
    }
    /// Enables search mode for the menu.
    ///
    /// For more details, please proceed to [`QuestionDetail::new_multi_select`].
    pub fn with_search(mut self) -> Self {
        self.enter_require.search_mode = WithSearch;
        self
    }
    /// Same as [`Self::with_search`], but allows customizing the search bar.
    pub fn with_custom_search(mut self, search_bar: TextBarOutfit<'a>) -> Self {
        self.enter_require.search_mode = WithCustomSearch(search_bar);
        self
    }
}
impl<'a, 'b> From<&'b mut QuestionDetail<'a, MultiSelectDetail<'a>>>
    for QuestionDetailShortLive<'a, 'b>
{
    fn from(q: &'b mut QuestionDetail<'a, MultiSelectDetail<'a>>) -> Self {
        QuestionDetailShortLive {
            hint: Cow::Borrowed(&q.hint),
            curr_input: &mut q.curr_input,
            enter_require: EnterRequire::MultiSelect(&mut q.enter_require),
        }
    }
}
impl<'a, 'b> QuestionDetail<'a, EnterRequire<'a, 'b>> {
    pub(super) fn get_multi_select(
        ms_data: &mut MultiSelectDetail,
        h: u16,
        c: u16,
    ) -> EnterResult<String> {
        multi_select(
            ms_data.menu_outfit,
            &ms_data.choices,
            h,
            c,
            "",
            &ms_data.select_limit,
            Some(&ms_data.curr_selected),
        )
        .and_then(|answers| {
            for (k, vs) in ms_data.conflicts.iter() {
                if answers.contains(k) && answers.iter().any(|a| vs.contains(a)) {
                    return InvalidEnter(format!(
                        "Can't select:  {:?}\
                                \r\nwhile selected: {}",
                        vs.iter()
                            .map(|&idx| ms_data.choices[idx])
                            .collect::<Vec<&str>>(),
                        ms_data.choices[*k]
                    ));
                }
            }
            ms_data.curr_selected = answers;
            OkEnter("Selected".to_string())
        })
    }
}
