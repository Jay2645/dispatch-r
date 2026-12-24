//! Lists the themes for the page, such as light and dark.

/// A theme is a set of colors for the page.
// TODO: Add a panel where a person chooses a theme. For now, the page has the
// colors that the person's device asks for.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Theme {
    /// Uses the colors that the person's device asks for.
    #[default]
    Auto,
    /// Dark words on a light page.
    Light,
    /// Light words on a dark page.
    Dark,
    /// Words and borders that stand out strongly from the page.
    HighContrast,
}

impl Theme {
    const ALL: [Self; 4] = [Self::Auto, Self::Light, Self::Dark, Self::HighContrast];

    /// Returns the name that the browser saves for this theme.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::Light => "light",
            Self::Dark => "dark",
            Self::HighContrast => "contrast",
        }
    }

    /// Finds the theme that has this name.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|theme| theme.name() == name)
    }

    /// Returns `more` if the page should have high contrast. Otherwise, returns
    /// `standard`. `asked` is true if the person's device asks for high
    /// contrast.
    pub fn contrast(self, asked: bool) -> &'static str {
        let high = self == Self::HighContrast || (self == Self::Auto && asked);
        if high { "more" } else { "standard" }
    }
}
