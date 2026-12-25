//! Connects Dispatch-R's page to the browser. The page asks the browser for the
//! web address, the languages that the person reads, and the colors that the
//! person prefers. The page also downloads files through the browser.

use std::fmt;
use std::pin::Pin;

use dioxus::CapturedError;
use dioxus::core::{anyhow, queue_effect};
use dioxus::prelude::*;
use dispatchrr_core::TextFile;
use gloo_net::http::Request;
use web_sys::js_sys::Intl::{
    DateTimeFormatOptions, DayFormat, MonthFormat, NumericFormat, WeekdayFormat,
};
use web_sys::js_sys::{Date, Function};
use web_sys::wasm_bindgen::JsCast;
use web_sys::wasm_bindgen::prelude::Closure;
use web_sys::{AbortController, FocusOptions, HtmlElement, MediaQueryList, Storage};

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

/// Writes a problem to the browser's console. A developer can read the problem
/// there.
pub fn warn(problem: &CapturedError) {
    // Without a browser, web-sys panics. The screen tests run without a
    // browser.
    if cfg!(target_family = "wasm") {
        web_sys::console::warn_1(&problem.to_string().into());
    }
}

/// The page keeps working while this task waits for the browser.
pub type BrowserTask<T> = Pin<Box<dyn Future<Output = T>>>;

/// Downloads the file at a web address. If no server answers, the result is the
/// browser's error. If the caller drops the task, the browser stops the
/// download.
pub type Download = fn(&'static str) -> BrowserTask<Result<Answer>>;

/// Holds the first part of the server's answer to a download. The rest of the
/// answer is the file.
pub struct Answer {
    /// This number is the answer's [HTTP status]. If the server sends the file,
    /// the status is 200.
    ///
    /// [HTTP status]: https://developer.mozilla.org/docs/Web/HTTP/Status
    pub status: u16,
    /// This text is the answer's `ETag`. Dispatch-R's server sends a different
    /// `ETag` for each new version of a file.
    pub etag: Option<String>,
    /// The answer came at this time. The number counts the milliseconds since
    /// the start of 1970. See [`date_and_time`](crate::words::date_and_time).
    pub time: f64,
    /// Reads the file. If the connection breaks, the result is the browser's
    /// error.
    pub text: BrowserTask<Result<String>>,
}

// Rust (https://rust-lang.org/) cannot print the task in `text`.
impl fmt::Debug for Answer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Answer")
            .field("status", &self.status)
            .field("etag", &self.etag)
            .field("time", &self.time)
            .finish_non_exhaustive()
    }
}

/// Downloads a file with the browser. See [`Download`].
pub fn download(address: &'static str) -> BrowserTask<Result<Answer>> {
    Box::pin(async move {
        let controller = AbortController::new().map_err(|problem| anyhow!("{problem:?}"))?;
        let running = RunningDownload(controller);
        let request = Request::get(address).abort_signal(Some(&running.0.signal()));
        let response = request.send().await?;

        Ok(Answer {
            status: response.status(),
            etag: response.headers().get("etag"),
            time: Date::now(),
            text: Box::pin(async move {
                let text = response.text().await?;
                drop(running);
                Ok(text)
            }),
        })
    })
}

// Stops a download when the page no longer waits for it. Without this type, the
// browser keeps downloading the file. If the page then starts a new download,
// both downloads run together.
struct RunningDownload(AbortController);

impl Drop for RunningDownload {
    fn drop(&mut self) {
        self.0.abort();
    }
}

/// Writes a date and a time of day in `language`, such as `en-US`. The times
/// are in the time zone of the person's device. See
/// [`date_and_time`](crate::words::date_and_time).
pub(crate) fn date_and_time_in(language: &str, milliseconds: f64) -> (String, String) {
    let date_format = DateTimeFormatOptions::new();
    date_format.set_weekday(WeekdayFormat::Long);
    date_format.set_month(MonthFormat::Long);
    date_format.set_day(DayFormat::Numeric);
    let time_format = DateTimeFormatOptions::new();
    time_format.set_hour(NumericFormat::Numeric);
    time_format.set_minute(NumericFormat::TwoDigit);

    let moment = Date::new(&milliseconds.into());
    let date = moment.to_locale_date_string(language, &date_format);
    let time = moment.to_locale_time_string_with_options(language, &time_format);
    (date.into(), time.into())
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
