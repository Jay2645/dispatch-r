//! Connects Dispatch-R's page to the browser. The page asks the browser for the
//! web address, the languages that the person reads, and the colors that the
//! person prefers.

use dioxus::core::queue_effect;
use dioxus::prelude::*;
use dispatchrr_core::TextFile;
use web_sys::js_sys::Function;
use web_sys::wasm_bindgen::JsCast;
use web_sys::wasm_bindgen::prelude::Closure;
use web_sys::{FocusOptions, HtmlElement, MediaQueryList, Storage};

use crate::frame::{Job, STYLE_SHEET, show_frame};
use crate::settings::{Settings, THEME_SETTING, Theme, saved_as};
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
    let settings = Settings {
        theme: use_theme(),
        save,
    };
    use_context_provider(|| words);
    let fragment = use_fragment();
    let frame = show_frame(home, jobs, &fragment(), settings)?;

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
        if let Some(window) = web_sys::window() {
            window.set_onhashchange(Some(&listen(move || follow.call(()))));
        }
    });

    fragment
}

// Makes a function for the browser to call when something changes, such as the
// web address. `into_js_value` keeps the function in memory until someone
// closes the page.
fn listen(action: impl FnMut() + 'static) -> Function {
    let listener = Closure::<dyn FnMut()>::new(action);
    listener.into_js_value().unchecked_into()
}

// Puts the theme on the `html` element, so that the style sheets can read it.
// TODO: Save the theme with the person's account. If the person signs in on
// another device, that device should show the same colors.
fn use_theme() -> Signal<Theme> {
    let theme = use_signal(saved_theme);
    let mut asked = use_signal(device_asks_for_contrast);
    let follow = use_callback(move |()| asked.set(device_asks_for_contrast()));

    use_hook(|| {
        if let Some(query) = contrast_query() {
            query.set_onchange(Some(&listen(move || follow.call(()))));
        }
    });

    use_effect(move || {
        let theme = theme();
        mark_page("data-theme", theme.name());
        mark_page("data-contrast", theme.contrast(asked()));
    });

    theme
}

fn save(setting: &str, value: &str) {
    let Some(storage) = storage() else {
        return;
    };

    if let Err(problem) = storage.set_item(&saved_as(setting), value) {
        web_sys::console::warn_1(&problem);
    }
}

fn saved_theme() -> Theme {
    let saved = storage().and_then(|storage| storage.get_item(&saved_as(THEME_SETTING)).ok()?);
    let theme = saved.and_then(|name| Theme::from_name(&name));
    theme.unwrap_or_default()
}

fn device_asks_for_contrast() -> bool {
    contrast_query().is_some_and(|query| query.matches())
}

fn contrast_query() -> Option<MediaQueryList> {
    let window = web_sys::window()?;
    window.match_media("(prefers-contrast: more)").ok()?
}

fn storage() -> Option<Storage> {
    web_sys::window()?.local_storage().ok()?
}

fn mark_page(attribute: &str, value: &str) {
    let Some(html) = find("html") else {
        return;
    };

    if let Err(problem) = html.set_attribute(attribute, value) {
        web_sys::console::warn_1(&problem);
    }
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

/// Moves the keyboard focus to a part of the page, such as a button. The page
/// does not scroll.
pub(crate) fn focus_without_scrolling(selector: &str) {
    let Some(element) = find(selector) else {
        return;
    };

    let options = FocusOptions::new();
    options.set_prevent_scroll(true);

    if let Err(problem) = element.focus_with_options(&options) {
        web_sys::console::warn_1(&problem);
    }
}

/// Moves the keyboard focus to the element that matches `selector`. The page
/// then scrolls to the top of that element. For example, a screen calls this
/// function when a person opens the next page of a long list.
pub fn show_from_top(selector: &str) {
    focus_without_scrolling(selector);

    if let Some(element) = find(selector) {
        element.scroll_into_view();
    }
}

fn find(selector: &str) -> Option<HtmlElement> {
    // Without a browser, web-sys panics. The screen tests run without a
    // browser.
    if cfg!(not(target_family = "wasm")) {
        return None;
    }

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
    if let Some(language) = words.language() {
        mark_page("lang", &language.to_string());
    }
}
