//! A layout can write a label code or a copy number after a car's road number.
//! This module splits the text into those parts, using the layout's settings.

use std::num::NonZeroU8;

use serde::{Deserialize, Serialize};

/// The layout's settings for label codes and copy numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RoadNumberSettings {
    /// How many digits a label code has. Use `None` if the layout has no label
    /// codes, or keeps them in the comment field.
    pub code_digits: Option<NonZeroU8>,
    /// How the layout writes a copy number.
    pub copy_form: CopyForm,
}

/// How a layout numbers copies of the same car.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CopyForm {
    /// Written `3150-1`.
    Plain,
    /// Written `3150-(1)`.
    Parentheses,
}

/// A road number, split into its parts. The hyphens and parentheses around a
/// part are dropped, so `3150-(1)` becomes `3150` and `1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RoadNumber {
    /// The base number, such as `12345` in `12345-0042`. It can be empty.
    pub base: String,
    /// The label code, such as `0042` in `12345-0042`.
    pub code: Option<String>,
    /// The item's number in a set, such as `1` in `12345-0042-1`. Only a road
    /// number with a label code can have one.
    pub item_number: Option<String>,
    /// The copy number, such as `1` in `3150-1`. A road number with a label
    /// code never has one.
    pub copy_number: Option<String>,
}

impl RoadNumber {
    /// Splits a road number into its parts. If the text has no label code or
    /// copy number, the whole text is the base number.
    pub fn read(text: &str, settings: RoadNumberSettings) -> RoadNumber {
        split_code(text, settings.code_digits)
            .or_else(|| split_copy_number(text, settings.copy_form))
            .unwrap_or_else(|| RoadNumber::with_base(text))
    }

    /// Returns a road number that has only a base number.
    pub fn with_base(base: &str) -> RoadNumber {
        RoadNumber {
            base: base.to_owned(),
            code: None,
            item_number: None,
            copy_number: None,
        }
    }
}

/// Finds the label code at the start of a comment field. Some people type the
/// code there. The field has to start with exactly `code_digits` digits.
pub fn code_in_comment(comment: &str, code_digits: NonZeroU8) -> Option<&str> {
    let first_digits = comment
        .split(|letter: char| !letter.is_ascii_digit())
        .next()?;
    is_code(first_digits, code_digits).then_some(first_digits)
}

fn split_code(text: &str, code_digits: Option<NonZeroU8>) -> Option<RoadNumber> {
    let digits = code_digits?;
    let (base, code, after_code) = text
        .match_indices('-')
        .filter_map(|(hyphen, _)| {
            let (base, rest) = text.split_at(hyphen);
            let mut parts = rest.splitn(3, '-').skip(1);
            Some((base, parts.next()?, parts.next()))
        })
        .find(|(_, part, _)| is_code(part, digits))?;

    if after_code.is_some_and(|item_number| !is_digits(item_number)) {
        return None;
    }

    Some(RoadNumber {
        code: Some(code.to_owned()),
        item_number: after_code.map(str::to_owned),
        ..RoadNumber::with_base(base)
    })
}

fn split_copy_number(text: &str, form: CopyForm) -> Option<RoadNumber> {
    let (base, ending) = text.rsplit_once('-')?;

    let copy_number = match form {
        CopyForm::Plain => ending,
        CopyForm::Parentheses => ending.strip_prefix('(')?.strip_suffix(')')?,
    };

    if base.is_empty() || !is_digits(copy_number) || copy_number.starts_with('0') {
        return None;
    }

    Some(RoadNumber {
        copy_number: Some(copy_number.to_owned()),
        ..RoadNumber::with_base(base)
    })
}

fn is_code(part: &str, digits: NonZeroU8) -> bool {
    part.len() == usize::from(digits.get()) && is_digits(part)
}

fn is_digits(part: &str) -> bool {
    !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit())
}
