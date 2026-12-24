//! Connects Dispatch-R's page to the browser. The page asks the browser for the
//! web address and for the languages that the person reads.

use dioxus::core::queue_effect;
use dioxus::prelude::*;
use dispatchrr_core::TextFile;
use web_sys::wasm_bindgen::JsCast;
use web_sys::wasm_bindgen::prelude::Closure;
use web_sys::{FocusOptions, HtmlElement};

use crate::frame::{Job, STYLE_SHEET, show_frame};
use crate::words::Words;

/// Reads the web address and draws the matching view in the reader's language.
/// Call this function once, in the page's root component. The CSS in `look`
/// gives the page its colors, font, and borders.
///
/// # Errors
///
/// The text comes from translation files. If one of the files has a mistake in
/// it, this function returns a
/// [`TextFileError`](dispatchrr_core::TextFileError). If a message is missing
/// from the files, this function returns a
/// [`MessageError`](dispatchrr_core::MessageError).
pub fn show_page(files: &[TextFile], look: &str, home: fn() -> Element, jobs: &[Job]) -> Element {
    let words = use_hook(|| Words::new(files, &browser_languages()))?;
    set_page_language(&words);
    use_context_provider(|| words);
    let fragment = use_fragment();
    let frame = show_frame(home, jobs, &fragment())?;

    rsx! {
        document::Style { {STYLE_SHEET} }
        document::Style { {look} }
        {frame}
    }
}

// Stores the end of the web address, such as `#home`. The page uses it to
// choose which view to draw. Links and the Back button change the address, and
// the page then draws another view.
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

/// Moves the keyboard focus to the open view. A screen reader then reads the
/// view from the top.
pub(crate) fn focus_view() {
    let Some(view) = find("main") else {
        return;
    };

    if let Err(problem) = view.focus() {
        web_sys::console::warn_1(&problem);
    }
}

/// Moves the keyboard focus to a part of the frame, such as a button. The page
/// does not scroll.
pub(crate) fn focus_in_frame(selector: &str) {
    let Some(element) = find(selector) else {
        return;
    };

    let options = FocusOptions::new();
    options.set_prevent_scroll(true);

    if let Err(problem) = element.focus_with_options(&options) {
        web_sys::console::warn_1(&problem);
    }
}

fn find(selector: &str) -> Option<HtmlElement> {
    let document = web_sys::window()?.document()?;
    let element = document.query_selector(selector).ok()??;
    element.dyn_into().ok()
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
