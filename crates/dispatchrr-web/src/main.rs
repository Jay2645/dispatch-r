//! Dispatch-R's web page. A browser runs this program.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

use dioxus::prelude::*;
use dispatchrr_look_friendly::STYLE_SHEET;
use dispatchrr_web_shell::browser::show_page;
use dispatchrr_web_shell::show_home;
use dispatchrr_web_shell::words::TEXT_FILES;

fn main() {
    dioxus::launch(page);
}

fn page() -> Element {
    show_page(TEXT_FILES, STYLE_SHEET, || show_home(&[]), &[])
}
