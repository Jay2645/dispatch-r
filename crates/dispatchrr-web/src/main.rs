//! Dispatch-R's web page. A browser runs this program.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

use dioxus::prelude::*;
use dispatchrr_web_shell::Home;
use dispatchrr_web_shell::words::{TEXT_FILES, Words};
use web_sys::HtmlElement;
use web_sys::wasm_bindgen::JsCast;

fn main() {
    dioxus::launch(page);
}

fn page() -> Element {
    let words = use_hook(|| Words::new(TEXT_FILES, &browser_languages()))?;
    set_page_language(&words);
    use_context_provider(|| words);
    rsx! { Home {} }
}

fn browser_languages() -> Vec<String> {
    let Some(window) = web_sys::window() else {
        return Vec::new();
    };

    let tags = window.navigator().languages();
    tags.iter().filter_map(|tag| tag.as_string()).collect()
}

// Dispatch-R sets the page's language after it finds out which languages the
// person reads.
fn set_page_language(words: &Words) {
    let document = web_sys::window().and_then(|window| window.document());
    let html = document.and_then(|document| document.document_element());
    let html = html.and_then(|html| html.dyn_into::<HtmlElement>().ok());

    if let (Some(html), Some(language)) = (html, words.language()) {
        html.set_lang(&language.to_string());
    }
}
