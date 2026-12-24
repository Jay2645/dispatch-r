//! Finds the words that Dispatch-R shows a person. The words are in
//! [Fluent](https://projectfluent.org/) text files that a translator can edit.
//! `docs/architecture/0002-translation.md` describes the files.
//!
//! [fluent-templates](https://github.com/XAMPPRocky/fluent-templates) panics
//! when two files use the same key. If a file has a mistake,
//! [i18n-embed](https://github.com/kellpossible/cargo-i18n) only logs it.
//! Dispatch-R has its own loader so that every mistake comes back as an error.
//!
//! TODO: Load the files that change railroad terms to suit a region, an era, or
//! a scale. The Realistic look needs them.

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::collections::btree_map::Entry;
use std::error::Error;
use std::fmt;

use fluent_bundle::concurrent::FluentBundle;
use fluent_bundle::resolver::ResolverError;
use fluent_bundle::resolver::errors::ReferenceKind;
use fluent_bundle::{FluentArgs, FluentError, FluentResource, FluentValue};
use fluent_langneg::{NegotiationStrategy, negotiate_languages};
use icu_decimal::DecimalFormatter;
use icu_decimal::input::Decimal;
use icu_decimal::options::DecimalFormatterOptions;
use icu_locale_core::Locale;
use intl_memoizer::Memoizable;
use intl_memoizer::concurrent::IntlLangMemoizer;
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
    // Holds a gibberish copy of every message. People see the gibberish when a
    // translation is missing.
    gibberish: BTreeMap<LanguageIdentifier, Messages>,
}

impl TextLookup {
    /// Loads the text files of every crate in the program.
    ///
    /// # Errors
    ///
    /// Returns a [`TextFileError`] if a file has a mistake in it, or if two
    /// files in one language use the same key.
    pub fn new(files: &[TextFile]) -> Result<Self, TextFileError> {
        let languages = load(files)?;
        let mut gibberish = load(files)?;

        for messages in gibberish.values_mut() {
            messages.set_transform(Some(imitate));
        }

        Ok(Self {
            languages,
            gibberish,
        })
    }

    /// Looks up a message. List the person's languages first and the layout's
    /// default language last. The lookup picks the first language that has text
    /// files. If those files do not have the message, people see gibberish.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageError`] if no language has the message, or if `args`
    /// is missing a value.
    pub fn message(
        &self,
        languages: &[LanguageIdentifier],
        key: &str,
        args: &FluentArgs<'_>,
    ) -> Result<String, MessageError> {
        let closest = self.closest_to(languages).into_iter();
        format_first(closest.chain(self.gibberish.values()), key, args)
    }

    /// Returns a list of words in the layout's language. Dispatch-R looks for
    /// these words in the names of places. For example, a place with `shelf` or
    /// `drawer` in its name is probably storage.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageError`] if nobody has written this list in the
    /// layout's language.
    pub fn matching_words(
        &self,
        layout_language: &LanguageIdentifier,
        key: &str,
    ) -> Result<Vec<String>, MessageError> {
        let closest = self.closest_to(std::slice::from_ref(layout_language));
        let list = format_first(closest.into_iter(), key, &FluentArgs::new())?;
        let words = list.lines().map(str::trim).filter(|word| !word.is_empty());
        Ok(words.map(str::to_owned).collect())
    }

    /// Returns the language that [`Self::message`] uses for a person. A phone
    /// set to `de-AT` can use the text files for `de`.
    ///
    /// TODO: Choose Traditional Chinese for a phone set to `zh-TW`.
    pub fn closest_language(
        &self,
        languages: &[LanguageIdentifier],
    ) -> Option<&LanguageIdentifier> {
        let loaded: Vec<_> = self.languages.keys().collect();
        let strategy = NegotiationStrategy::Filtering;
        let closest = negotiate_languages(languages, &loaded, None, strategy);
        closest.first().map(|language| **language)
    }

    fn closest_to(&self, languages: &[LanguageIdentifier]) -> Option<&Messages> {
        self.languages.get(self.closest_language(languages)?)
    }
}

impl fmt::Debug for TextLookup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let tags = self.languages.keys().map(LanguageIdentifier::to_string);
        f.debug_set().entries(tags).finish()
    }
}

fn imitate(text: &str) -> Cow<'_, str> {
    let upside_down = false;
    let lengthen = true;
    let gibberish = fluent_pseudo::transform(text, upside_down, lengthen);
    // `fluent_pseudo` cannot change Russian letters. Brackets around the text
    // tell people that a translation is missing.
    format!("[{gibberish}]").into()
}

fn load(files: &[TextFile]) -> Result<BTreeMap<LanguageIdentifier, Messages>, TextFileError> {
    let mut languages = BTreeMap::new();

    for file in files {
        add_file(&mut languages, file).map_err(|mistakes| TextFileError {
            path: file.path,
            mistakes,
        })?;
    }

    Ok(languages)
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
            messages.set_formatter(Some(write_number));
            entry.insert(messages)
        }
    };

    messages
        .add_resource(resource)
        .map_err(|errors| join(&errors))
}

// Writes a number the way that people write it in the language of the message.
// An English reader sees `12,345`, and a German reader sees `12.345`.
fn write_number(value: &FluentValue<'_>, formats: &IntlLangMemoizer) -> Option<String> {
    let FluentValue::Number(number) = value else {
        return None;
    };
    let number = Decimal::try_from_str(&number.as_string()).ok()?;
    let write = |format: &NumberFormat| format.0.format(&number).to_string();
    formats.with_try_get((), write).ok()
}

struct NumberFormat(DecimalFormatter);

// Fluent makes one `NumberFormat` for each language and keeps it.
impl Memoizable for NumberFormat {
    type Args = ();
    type Error = Box<dyn Error>;

    fn construct(language: LanguageIdentifier, (): ()) -> Result<Self, Self::Error> {
        let language: Locale = language.to_string().parse()?;
        let format =
            DecimalFormatter::try_new(language.into(), DecimalFormatterOptions::default())?;
        Ok(Self(format))
    }
}

fn line_number(text: &str, position: usize) -> usize {
    let text_before = text.bytes().take(position);
    text_before.filter(|byte| *byte == b'\n').count() + 1
}

fn format_first<'a>(
    languages: impl Iterator<Item = &'a Messages>,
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

        if problems.iter().any(is_missing_value) {
            break;
        }
    }

    Err(error)
}

// Nobody would spot a missing value in the middle of gibberish, so the lookup
// returns an error instead.
fn is_missing_value(problem: &FluentError) -> bool {
    let FluentError::ResolverError(ResolverError::Reference(reference)) = problem else {
        return false;
    };
    matches!(reference, ReferenceKind::Variable { .. })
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
    /// The lookup cannot find a message with this key.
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
            Self::Missing(key) => write!(f, "cannot find a message named {key}"),
            Self::Incomplete { key, problems } => write!(f, "message {key}: {problems}"),
        }
    }
}

impl Error for MessageError {}
