//! Finds the words that Dispatch-R shows a person. The words are in
//! [Fluent](https://projectfluent.org/) text files that a translator can edit.
//! `docs/architecture/0002-translation.md` describes the files.
//!
//! [fluent-templates](https://github.com/XAMPPRocky/fluent-templates) panics
//! when two files use the same key. If a file has a mistake,
//! [i18n-embed](https://github.com/kellpossible/cargo-i18n) only logs it.
//! Dispatch-R has its own loader so that every mistake comes back as an error.
//!
//! TODO: Load the files that change railroad terms to suit a region or a scale.
//! The Realistic look needs them.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::error::Error;
use std::fmt;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentError, FluentResource};
use fluent_langneg::{NegotiationStrategy, negotiate_languages};
use unic_langid::LanguageIdentifier;

type Messages = FluentBundle<FluentResource>;

/// A text file that a crate builds into the program.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TextFile {
    /// The language of the file. American English is `en-US`.
    pub language: &'static str,
    /// Error messages use this path to name the file.
    pub path: &'static str,
    /// The contents of the file.
    pub text: &'static str,
}

/// Holds Dispatch-R's text in every language it has been translated into.
pub struct TextLookup {
    languages: BTreeMap<LanguageIdentifier, Messages>,
}

impl TextLookup {
    /// Loads the text files of every crate in the program.
    ///
    /// # Errors
    ///
    /// Returns a [`TextFileError`] if a file has a mistake in it, or if two
    /// files in one language use the same key.
    pub fn new(files: &[TextFile]) -> Result<Self, TextFileError> {
        let mut languages = BTreeMap::new();

        for file in files {
            add_file(&mut languages, file).map_err(|mistakes| TextFileError {
                path: file.path,
                mistakes,
            })?;
        }

        Ok(Self { languages })
    }

    /// Looks up a message. List the person's languages first and the layout's
    /// default language last. The lookup picks the first language that has text
    /// files.
    ///
    /// TODO: Show gibberish if the message is not translated, so that people
    /// notice the gap.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageError`] if the message is not translated, or if
    /// `args` is missing a value.
    pub fn message(
        &self,
        languages: &[LanguageIdentifier],
        key: &str,
        args: &FluentArgs<'_>,
    ) -> Result<String, MessageError> {
        let missing = || MessageError::Missing(key.to_owned());
        let messages = self.closest_to(languages).ok_or_else(missing)?;
        let message = messages.get_message(key).ok_or_else(missing)?;
        let pattern = message.value().ok_or_else(missing)?;
        let mut problems = Vec::new();
        let text = messages.format_pattern(pattern, Some(args), &mut problems);

        if !problems.is_empty() {
            return Err(MessageError::Incomplete {
                key: key.to_owned(),
                problems: join(&problems),
            });
        }

        Ok(text.into_owned())
    }

    // A phone set to `de-AT` can use the text files for `de`. TODO: Choose
    // Traditional Chinese for a phone set to `zh-TW`.
    fn closest_to(&self, languages: &[LanguageIdentifier]) -> Option<&Messages> {
        let loaded: Vec<_> = self.languages.keys().collect();
        let strategy = NegotiationStrategy::Filtering;
        let closest = negotiate_languages(languages, &loaded, None, strategy);
        self.languages.get(**closest.first()?)
    }
}

impl fmt::Debug for TextLookup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tags = self.languages.keys().map(LanguageIdentifier::to_string);
        f.debug_set().entries(tags).finish()
    }
}

fn add_file(
    languages: &mut BTreeMap<LanguageIdentifier, Messages>,
    file: &TextFile,
) -> Result<(), String> {
    let language: LanguageIdentifier = file
        .language
        .parse()
        .map_err(|error| format!("language {}: {error}", file.language))?;
    let resource = FluentResource::try_new(file.text.to_owned()).map_err(|(_, errors)| {
        let line = |position| line_number(file.text, position);
        let mistakes = errors
            .iter()
            .map(|error| format!("line {}: {error}", line(error.pos.start)));
        mistakes.collect::<Vec<_>>().join("; ")
    })?;

    let messages = match languages.entry(language) {
        Entry::Occupied(entry) => entry.into_mut(),
        Entry::Vacant(entry) => {
            let mut messages = Messages::new_concurrent(vec![entry.key().clone()]);
            messages.add_builtins().map_err(|error| error.to_string())?;
            entry.insert(messages)
        }
    };

    messages
        .add_resource(resource)
        .map_err(|errors| join(&errors))
}

fn line_number(text: &str, position: usize) -> usize {
    let text_before = text.bytes().take(position);
    text_before.filter(|byte| *byte == b'\n').count() + 1
}

fn join(problems: &[FluentError]) -> String {
    let problems: Vec<_> = problems.iter().map(FluentError::to_string).collect();
    problems.join("; ")
}

/// The mistakes that keep a text file from loading.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TextFileError {
    /// The path of the file with the mistakes.
    pub path: &'static str,
    /// Describes each mistake. If Fluent cannot read a line, the description
    /// starts with the line number.
    pub mistakes: String,
}

impl fmt::Display for TextFileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.path, self.mistakes)
    }
}

impl Error for TextFileError {}

/// An error from looking up a message.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MessageError {
    /// The message with this key is not translated.
    Missing(String),
    /// The message uses a value or a Fluent term that the lookup cannot find.
    Incomplete {
        /// The key of the message.
        key: String,
        /// The missing values and terms.
        problems: String,
    },
}

impl fmt::Display for MessageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Missing(key) => write!(f, "message {key} is not translated"),
            Self::Incomplete { key, problems } => write!(f, "message {key}: {problems}"),
        }
    }
}

impl Error for MessageError {}
