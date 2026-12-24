//! Tests the settings that a person can choose for the page.

use dispatchrr_web_shell::settings::Theme;

#[test]
fn a_saved_theme_is_found_again() {
    for theme in [Theme::Auto, Theme::Light, Theme::Dark, Theme::HighContrast] {
        assert_eq!(Theme::from_name(theme.name()), Some(theme));
    }

    assert_eq!(Theme::from_name("sepia"), None);
}

#[test]
fn only_auto_follows_the_contrast_that_the_device_asks_for() {
    let cases = [
        (Theme::Auto, false, "standard"),
        (Theme::Auto, true, "more"),
        (Theme::Light, true, "standard"),
        (Theme::Dark, true, "standard"),
        (Theme::HighContrast, false, "more"),
    ];

    for (theme, asked, contrast) in cases {
        assert_eq!(
            theme.contrast(asked),
            contrast,
            "theme: {theme:?}, device asks for high contrast: {asked}"
        );
    }
}
