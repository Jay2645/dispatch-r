//! Dispatch-R's web page. A browser runs this program.

// The workspace sets this too. Repeating it here keeps the rule if this crate's
// Cargo.toml stops using the workspace lints.
#![forbid(unsafe_code)]

use dioxus::core::queue_effect;
use dioxus::prelude::*;
use dispatchrr_web_shell::Home;
use dispatchrr_web_shell::views::{HOME, View, show_view};
use dispatchrr_web_shell::words::{TEXT_FILES, Words};
use web_sys::HtmlElement;
use web_sys::wasm_bindgen::JsCast;
use web_sys::wasm_bindgen::prelude::Closure;

const VIEWS: &[View] = &[View {
    name: HOME,
    draw: Home,
}];

fn main() {
    dioxus::launch(page);
}

fn page() -> Element {
    let words = use_hook(|| Words::new(TEXT_FILES, &browser_languages()))?;
    set_page_language(&words);
    use_context_provider(|| words);
    let fragment = use_fragment();
    show_view(VIEWS, &fragment())
}

// Keeps the part of the web address that names the view. For the first page,
// that part is `#home`. Links and the Back button change the address, and the
// page then draws another view.
fn use_fragment() -> Signal<String> {
    let mut fragment = use_signal(current_fragment);
    let follow = use_callback(move |()| {
        fragment.set(current_fragment());
        queue_effect(focus_view);
    });

    use_hook(|| {
        let listener = Closure::<dyn FnMut()>::new(move || follow.call(()));

        if let Some(window) = web_sys::window() {
            window.set_onhashchange(Some(listener.as_ref().unchecked_ref()));
        }

        // The page listens for a new web address until someone closes the page.
        // `forget` stops the program from dropping the listener early.
        listener.forget();
    });

    fragment
}

fn current_fragment() -> String {
    let location = web_sys::window().map(|window| window.location());
    let fragment = location.and_then(|location| location.hash().ok());
    fragment.unwrap_or_default()
}

// Moves the keyboard focus to the new view. A screen reader then reads the new
// view from the top.
fn focus_view() {
    let document = web_sys::window().and_then(|window| window.document());
    let main = document.and_then(|document| document.query_selector("main").ok()?);

    let Some(main) = main.and_then(|main| main.dyn_into::<HtmlElement>().ok()) else {
        return;
    };

    if let Err(problem) = main.focus() {
        web_sys::console::warn_1(&problem);
    }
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
