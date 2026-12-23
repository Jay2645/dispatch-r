//! Finds the words that Dispatch-R shows a person. The words are in
//! [Fluent](https://projectfluent.org/) text files that a translator can edit.
//! `docs/architecture/0002-translation.md` describes the files.
//!
//! If a text file or a message has a mistake, this module returns an error. The
//! library [fluent-templates](https://github.com/XAMPPRocky/fluent-templates)
//! panics if two files use the same key. If a text file has a mistake,
//! [i18n-embed](https://github.com/kellpossible/cargo-i18n) logs it and keeps
//! going.
//!
//! TODO: Load the region and scale files, which change some railroad terms. The
//! Realistic look needs them.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::error::Error;
use std::fmt;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::{FluentArgs, FluentError, FluentResource};
use fluent_langneg::{NegotiationStrategy, negotiate_languages};
use unic_langid::LanguageIdentifier;

/// Dispatch-R's text is written in American English first.
const SOURCE_LANGUAGE: &str = "en-US";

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

    /// Puts the values from `args` into a message, and returns the text. If the
    /// message is not translated yet, the text is in American English.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageError`] if the American English files do not have the
    /// key, or if `args` is missing a value.
    pub fn message(
        &self,
        language: &LanguageIdentifier,
        key: &str,
        args: &FluentArgs<'_>,
    ) -> Result<String, MessageError> {
        let mut languages = self.languages.iter();
        let english = languages.find(|(tag, _)| **tag == SOURCE_LANGUAGE);
        let mut choices = self.closest_to(language);
        choices.extend(english.map(|(_, messages)| messages));
        format_first(&choices, key, args)
    }

    // A phone set to `de-AT` can use the text files for `de`.
    fn closest_to(&self, language: &LanguageIdentifier) -> Vec<&Messages> {
        let loaded: Vec<_> = self.languages.keys().collect();
        let strategy = NegotiationStrategy::Filtering;
        let closest = negotiate_languages(&[language], &loaded, None, strategy);
        let messages = closest.iter().filter_map(|tag| self.languages.get(**tag));
        messages.collect()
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

fn format_first(
    languages: &[&Messages],
    key: &str,
    args: &FluentArgs<'_>,
) -> Result<String, MessageError> {
    let mut error = MessageError::Missing(key.to_owned());

    for messages in languages {
        let Some(pattern) = messages
            .get_message(key)
            .and_then(|message| message.value())
        else {
            continue;
        };
        let mut problems = Vec::new();
        let text = messages.format_pattern(pattern, Some(args), &mut problems);

        if problems.is_empty() {
            return Ok(text.into_owned());
        }

        error = MessageError::Incomplete {
            key: key.to_owned(),
            problems: join(&problems),
        };
    }

    Err(error)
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
    /// No message has this key.
    Missing(String),
    /// The message needs a value or a Fluent term that is missing.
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
            Self::Missing(key) => write!(f, "no message has the key {key}"),
            Self::Incomplete { key, problems } => write!(f, "message {key}: {problems}"),
        }
    }
}

impl Error for MessageError {}
