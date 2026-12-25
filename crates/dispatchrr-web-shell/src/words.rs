//! Looks up the text for each screen in a language that the person reads.

use std::rc::Rc;

use dioxus::Result;
use dioxus::core::anyhow;
use dioxus::prelude::try_consume_context;
use dispatchrr_core::{
    FluentArgs, LanguageIdentifier, MessageError, TextFile, TextFileError, TextLookup,
};

use crate::browser::date_and_time_in;

/// The text files of this crate.
pub const TEXT_FILES: &[TextFile] = &[
    TextFile {
        language: "en-GB",
        path: "crates/dispatchrr-web-shell/i18n/en-GB/dispatchrr-web-shell.ftl",
        text: include_str!("../i18n/en-GB/dispatchrr-web-shell.ftl"),
    },
    TextFile {
        language: "en-US",
        path: "crates/dispatchrr-web-shell/i18n/en-US/dispatchrr-web-shell.ftl",
        text: include_str!("../i18n/en-US/dispatchrr-web-shell.ftl"),
    },
];

/// Holds the words of every screen. The page gives them to its components as a
/// [Dioxus](https://dioxuslabs.com/) context.
#[derive(Debug, Clone)]
pub struct Words {
    texts: Rc<TextLookup>,
    languages: Vec<LanguageIdentifier>,
}

impl Words {
    /// Loads the text files of every screen. `preferred` lists the languages
    /// that the person reads. Each language is a code, such as `en-GB`. Put the
    /// person's favorite first.
    ///
    /// # Errors
    ///
    /// Returns a [`TextFileError`] if a file has a mistake in it.
    pub fn new(files: &[TextFile], preferred: &[String]) -> Result<Self, TextFileError> {
        let texts = Rc::new(TextLookup::new(files)?);
        // TODO: Fall back to the layout's default language. Someone whose
        // language has no translation sees American English, even on a German
        // layout.
        let tags = preferred.iter().map(String::as_str).chain(["en-US"]);
        let languages = tags.filter_map(|tag| tag.parse().ok()).collect();
        Ok(Self { texts, languages })
    }

    /// Returns the language that the person sees. A screen reader uses this
    /// language to pronounce the words.
    pub fn language(&self) -> Option<&LanguageIdentifier> {
        self.texts.closest_language(&self.languages)
    }
}

/// Looks up a message in the [`Words`] that the page shares with its
/// components.
///
/// # Errors
///
/// Returns a [`MessageError`] if no language has the message, or if the page
/// does not provide the words.
pub fn message(key: &str) -> Result<String, MessageError> {
    message_with(key, &FluentArgs::new())
}

/// Looks up a message with gaps in it, such as `Page { $page }`. `args` holds a
/// value for each gap. Pass a year or a road number as a string. If you pass
/// 1995 as a number, the person sees `1,995`.
///
/// # Errors
///
/// Returns a [`MessageError`] if no language has the message, if `args` is
/// missing a value, or if the page does not provide the words.
pub fn message_with(key: &str, args: &FluentArgs<'_>) -> Result<String, MessageError> {
    let words: Words =
        try_consume_context().ok_or_else(|| MessageError::Missing(key.to_owned()))?;
    words.texts.message(&words.languages, key, args)
}

/// Has the type of [`date_and_time`]. A screen should take the function as a
/// value of this type. A test without a browser can then use another function.
pub type DateAndTime = fn(f64) -> Result<(String, String)>;

/// Turns a time into two texts, such as "Wednesday, November 25" and "8:15 PM".
/// `milliseconds` counts from the start of 1970. This function works only in a
/// browser.
///
/// # Errors
///
/// If the page does not provide the [`Words`], this function returns an error.
pub fn date_and_time(milliseconds: f64) -> Result<(String, String)> {
    let words = try_consume_context::<Words>();
    let language = words.as_ref().and_then(Words::language);
    let language = language.ok_or_else(|| anyhow!("the page has no language"))?;

    // The first call takes about 50 milliseconds on a slow phone. Call this
    // function only if a person needs to see the date.
    Ok(date_and_time_in(&language.to_string(), milliseconds))
}
