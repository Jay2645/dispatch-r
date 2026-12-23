//! Draws the first page without a browser and reads its words.

use dioxus::prelude::*;
use dispatchrr_web_shell::Home;
use dispatchrr_web_shell::words::{TEXT_FILES, Words};

#[component]
fn Page(language: String) -> Element {
    let words = Words::new(TEXT_FILES, &[language])?;
    use_context_provider(|| words);
    rsx! { Home {} }
}

#[test]
fn the_first_page_has_a_heading_and_one_line() {
    let page = dioxus_ssr::render_element(rsx! { Page { language: "en-GB" } });
    assert_eq!(
        page,
        "<main><h1>Home</h1><p>No screens are installed.</p></main>"
    );
}

#[test]
fn screen_readers_get_the_language_of_the_words() {
    for (preferred, shown) in [("en-GB", "en-GB"), ("pl", "en-US"), ("?", "en-US")] {
        let words = Words::new(TEXT_FILES, &[preferred.to_owned()]).unwrap();
        assert_eq!(words.language(), Some(&shown.parse().unwrap()));
    }
}
