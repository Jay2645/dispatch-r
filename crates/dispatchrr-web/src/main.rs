//! Dispatch-R's web page. A browser runs this program.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

use dioxus::prelude::*;
use dispatchrr_web_shell::Home;
use dispatchrr_web_shell::browser::show_page;
use dispatchrr_web_shell::views::{HOME, View};
use dispatchrr_web_shell::words::TEXT_FILES;

const VIEWS: &[View] = &[View {
    name: HOME,
    draw: Home,
}];

fn main() {
    dioxus::launch(page);
}

fn page() -> Element {
    show_page(TEXT_FILES, VIEWS)
}
