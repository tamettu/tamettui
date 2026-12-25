/// Defines the color for [`TextBarOutfit`] and [`MenuOutfit`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Color {
    /// Raw ANSI SGR color code
    Ansi(u8),
    Front256(u8),
    Background256(u8),
    FrontRgb(u8, u8, u8),
    BackgroundRgb(u8, u8, u8),
}
impl std::fmt::Display for Color {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Ansi(color) => write!(f, "{color}"),
            Self::Front256(color256) => write!(f, "38;5;{color256}"),
            Self::Background256(color256) => write!(f, "48;5;{color256}"),
            Self::FrontRgb(r, g, b) => write!(f, "38;2;{r};{g};{b}"),
            Self::BackgroundRgb(r, g, b) => write!(f, "48;2;{r};{g};{b}"),
        }
    }
}
