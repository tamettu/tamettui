#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
/// Defines the boundaries for [`TextBarOutfit`] and [`MenuOutfit`]
pub struct BoxCaseOutfit<'a> {
    pub box_vec: &'a str,
    pub box_hor: &'a str,
    pub box_top_left: &'a str,
    pub box_top_right: &'a str,
    pub box_bottom_left: &'a str,
    pub box_bottom_right: &'a str,
}
impl<'a> BoxCaseOutfit<'a> {
    pub fn new(
        box_vec: &'a str,
        box_hor: &'a str,
        box_top_left: &'a str,
        box_top_right: &'a str,
        box_bottom_left: &'a str,
        box_bottom_right: &'a str,
    ) -> Self {
        BoxCaseOutfit {
            box_vec,
            box_hor,
            box_top_left,
            box_top_right,
            box_bottom_left,
            box_bottom_right,
        }
    }
    chain_creator! {
        box_vec: &'a str,
        box_hor: &'a str,
        box_top_left: &'a str,
        box_top_right: &'a str,
        box_bottom_left: &'a str,
        box_bottom_right: &'a str,
    }
}
