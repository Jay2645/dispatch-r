//! Reads the settings that a person confirmed when they installed Dispatch-R.
//! The settings are in a [TOML](https://toml.io/) file.
//! `docs/architecture/0005-inventory.md` has an example. We refuse a file with
//! a mistake in it. One wrong setting can make a car look lost.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt;
use std::num::NonZeroU8;

use dispatchrr_equipment::{CopyForm, LabelCodes, LayoutSettings, PlaceSettings, Role};
use serde::Deserialize;

/// A mistake in a settings file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsError {
    /// The line with the mistake. The first line is 1. If `label_codes` or
    /// `copy_numbers` is missing, the line is 1.
    pub line: usize,
    /// What is wrong, in English.
    pub problem: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SettingsFile {
    label_codes: CodesInFile,
    copy_numbers: CopiesInFile,
    #[serde(default)]
    places: BTreeMap<String, PlaceInFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PlaceInFile {
    role: Option<RoleInFile>,
    label_codes: Option<CodesInFile>,
}

// `InComment(4)` is for label codes with four digits.
#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum CodesInFile {
    None,
    AfterRoadNumber(NonZeroU8),
    InComment(NonZeroU8),
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum CopiesInFile {
    Plain,
    Parentheses,
}

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
enum RoleInFile {
    Layout,
    Storage,
    Shop,
    Fault,
    Stage,
}

/// Reads the text of a settings file. The caller has to check the settings
/// against the layout. Every place must exist, and a place with the role
/// `fault` or `stage` must not contain other places.
///
/// # Errors
///
/// Returns a [`SettingsError`] if the file has a mistake in it.
pub fn read_settings(text: &str) -> Result<LayoutSettings, SettingsError> {
    let file: SettingsFile = toml::from_str(text).map_err(|error| settings_error(text, &error))?;

    Ok(LayoutSettings {
        label_codes: file.label_codes.into(),
        copy_form: match file.copy_numbers {
            CopiesInFile::Plain => CopyForm::Plain,
            CopiesInFile::Parentheses => CopyForm::Parentheses,
        },
        places: place_settings(file.places),
    })
}

fn settings_error(text: &str, error: &toml::de::Error) -> SettingsError {
    let start = error.span().map_or(0, |span| span.start);
    let line_breaks = text.bytes().take(start).filter(|&byte| byte == b'\n');

    SettingsError {
        line: line_breaks.count() + 1,
        problem: error.message().to_owned(),
    }
}

fn place_settings(places: BTreeMap<String, PlaceInFile>) -> BTreeMap<String, PlaceSettings> {
    let places = places.into_iter().map(|(id, place)| {
        let settings = PlaceSettings {
            role: place.role.map(Into::into),
            label_codes: place.label_codes.map(Into::into),
        };
        (id, settings)
    });
    places.collect()
}

impl From<CodesInFile> for LabelCodes {
    fn from(codes: CodesInFile) -> Self {
        match codes {
            CodesInFile::None => LabelCodes::Unused,
            CodesInFile::AfterRoadNumber(digits) => LabelCodes::AfterRoadNumber(digits),
            CodesInFile::InComment(digits) => LabelCodes::InComment(digits),
        }
    }
}

impl From<RoleInFile> for Role {
    fn from(role: RoleInFile) -> Self {
        match role {
            RoleInFile::Layout => Role::Layout,
            RoleInFile::Storage => Role::Storage,
            RoleInFile::Shop => Role::Shop,
            RoleInFile::Fault => Role::Fault,
            RoleInFile::Stage => Role::Stage,
        }
    }
}

impl fmt::Display for SettingsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "line {}: {}", self.line, self.problem)
    }
}

impl Error for SettingsError {}
