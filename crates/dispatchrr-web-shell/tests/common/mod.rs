//! The tests in this folder draw pages. This module makes the settings for
//! those pages.

use dioxus::prelude::*;
use dispatchrr_web_shell::settings::{Settings, Theme};

/// Returns the settings for a test page. The page does not save a person's
/// choices.
pub fn use_settings() -> Settings {
    Settings {
        theme: use_signal(Theme::default),
        save: |_, _| {},
    }
}
