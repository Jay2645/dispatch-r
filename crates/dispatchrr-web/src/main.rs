//! Dispatch-R's web page. A browser runs this program.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

use dioxus::prelude::*;
use dispatchrr_core::TextFile;
use dispatchrr_inventory_screens::{LayoutItems, RequestTimes, SHOP};
use dispatchrr_web_shell::Home;
use dispatchrr_web_shell::browser::{download, show_page};
use dispatchrr_web_shell::frame::Job;
use dispatchrr_web_shell::words::{self, date_and_time};

const JOBS: &[Job] = &[SHOP];

fn main() {
    dioxus::launch(page);
}

fn page() -> Element {
    use_context_provider(|| LayoutItems::new(download, date_and_time, RequestTimes::default()));
    let style = [
        dispatchrr_inventory_screens::STYLE_SHEET,
        dispatchrr_look_friendly::STYLE_SHEET,
    ];
    show_page(&text_files(), &style.concat(), Home, JOBS)
}

fn text_files() -> Vec<TextFile> {
    let files = [
        words::TEXT_FILES,
        dispatchrr_equipment::TEXT_FILES,
        dispatchrr_inventory_screens::TEXT_FILES,
    ];
    files.concat()
}

#[cfg(test)]
mod tests {
    use super::text_files;

    #[test]
    fn the_page_has_the_words_of_every_crate_that_it_uses() {
        let keys = [
            "web-shell-home",
            "equipment-type-boxcar",
            "inventory-road-number",
        ];

        for key in keys {
            let has_key = text_files().iter().any(|file| file.text.contains(key));
            assert!(has_key, "{key}");
        }
    }
}
