//! Reads the words to look for in the names of locations and tracks. The rules
//! for the lists are in `docs/architecture/0002-translation.md`, under "Words
//! to look for in typed names".

use dispatchrr_core::{LanguageIdentifier, MessageError, TextFile, TextLookup};

/// This crate's text files. Give them to `TextLookup::new` together with the
/// files of the other crates.
pub const TEXT_FILES: &[TextFile] = &[
    TextFile {
        language: "en-GB",
        path: "crates/dispatchrr-equipment/i18n/en-GB/dispatchrr-equipment.ftl",
        text: include_str!("../i18n/en-GB/dispatchrr-equipment.ftl"),
    },
    TextFile {
        language: "en-US",
        path: "crates/dispatchrr-equipment/i18n/en-US/dispatchrr-equipment.ftl",
        text: include_str!("../i18n/en-US/dispatchrr-equipment.ftl"),
    },
    TextFile {
        language: "en-GB",
        path: "crates/dispatchrr-equipment/i18n/en-GB/matching-words.ftl",
        text: include_str!("../i18n/en-GB/matching-words.ftl"),
    },
    TextFile {
        language: "en-US",
        path: "crates/dispatchrr-equipment/i18n/en-US/matching-words.ftl",
        text: include_str!("../i18n/en-US/matching-words.ftl"),
    },
];

/// The words that this crate looks for, in the layout's language.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MatchingWords {
    pub(crate) storage: Vec<String>,
    pub(crate) shop: Vec<String>,
    pub(crate) fault: Vec<String>,
    pub(crate) stage: Vec<String>,
    pub(crate) neutral: Vec<String>,
}

impl MatchingWords {
    /// Reads every list of words.
    ///
    /// # Errors
    ///
    /// Returns a [`MessageError`] if any list is missing in the layout's
    /// language. In that case, suggest no roles. Lists in another language
    /// would lead to wrong suggestions.
    pub fn read(
        texts: &TextLookup,
        layout_language: &LanguageIdentifier,
    ) -> Result<Self, MessageError> {
        let read_list = |key| -> Result<Vec<String>, MessageError> {
            let list = texts.matching_words(layout_language, key)?;
            Ok(list
                .iter()
                .map(|word| split_words(word).join(" "))
                .collect())
        };

        Ok(Self {
            storage: read_list("equipment-storage-words")?,
            shop: read_list("equipment-shop-words")?,
            fault: read_list("equipment-fault-words")?,
            stage: read_list("equipment-stage-words")?,
            neutral: read_list("equipment-neutral-words")?,
        })
    }
}

// Splits a name, or an entry in a list, into lowercase words. The name
// `Wagen-Kiste` then matches the entry `wagen kiste`.
pub(crate) fn split_words(name: &str) -> Vec<String> {
    name.to_lowercase()
        .split(|letter: char| !letter.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests {
    use std::error::Error;

    use super::*;

    const GERMAN: &str = "
equipment-storage-words =
    Regal
    Wagen-Kiste
equipment-shop-words = werkstatt
equipment-fault-words = defekt
equipment-stage-words = lackieren
equipment-neutral-words = keller
";

    fn read_german(text: &'static str) -> Result<MatchingWords, Box<dyn Error>> {
        let german = TextFile {
            language: "de",
            path: "de/matching-words.ftl",
            text,
        };
        let files = [TEXT_FILES, &[german]].concat();
        let texts = TextLookup::new(&files)?;
        Ok(MatchingWords::read(&texts, &"de".parse()?)?)
    }

    #[test]
    fn every_language_has_every_list() -> Result<(), Box<dyn Error>> {
        let texts = TextLookup::new(TEXT_FILES)?;
        assert!(TEXT_FILES.iter().any(|file| file.language == "en-US"));

        for file in TEXT_FILES {
            MatchingWords::read(&texts, &file.language.parse()?)?;
        }

        Ok(())
    }

    #[test]
    fn a_british_layout_uses_british_words() -> Result<(), Box<dyn Error>> {
        let texts = TextLookup::new(TEXT_FILES)?;
        let british = MatchingWords::read(&texts, &"en-GB".parse()?)?;
        let american = MatchingWords::read(&texts, &"en-US".parse()?)?;

        assert!(british.storage.contains(&"cupboard".to_owned()));
        assert!(!american.storage.contains(&"cupboard".to_owned()));
        assert!(!british.shop.contains(&"shop".to_owned()));
        assert!(american.shop.contains(&"shop".to_owned()));
        Ok(())
    }

    #[test]
    fn each_list_is_read_in_the_layouts_language() -> Result<(), Box<dyn Error>> {
        let expected = MatchingWords {
            storage: vec!["regal".to_owned(), "wagen kiste".to_owned()],
            shop: vec!["werkstatt".to_owned()],
            fault: vec!["defekt".to_owned()],
            stage: vec!["lackieren".to_owned()],
            neutral: vec!["keller".to_owned()],
        };
        assert_eq!(read_german(GERMAN)?, expected);
        Ok(())
    }

    #[test]
    fn a_missing_list_is_an_error() {
        let (without_neutral, _) = GERMAN.split_once("equipment-neutral").unwrap();
        let error = read_german(without_neutral).unwrap_err().to_string();
        assert_eq!(error, "cannot find a message named equipment-neutral-words");

        let no_lists = read_german("shop-title = Werkstatt").unwrap_err();
        assert!(no_lists.to_string().contains("equipment-storage-words"));
    }
}
