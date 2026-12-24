//! Helps a test find words that someone wrote directly into the code of a
//! screen. If a translation is missing, Dispatch-R shows gibberish in square
//! brackets instead. The test draws a screen with every translation missing. If
//! a word is outside the square brackets, someone wrote that word directly into
//! the code.
//!
//! A screen also shows data, such as the name of a car. If your test makes up a
//! name, put square brackets around the name, as in `[ATSF 2650]`.
//!
//! A test loads this file with `#[path = "common/gibberish.rs"]`. If your test
//! is in another crate, write the path from your test's folder to this file.

/// Lists the attributes whose words people see or hear.
pub const ATTRIBUTES_WITH_WORDS: [&str; 10] = [
    "abbr",
    "alt",
    "aria-description",
    "aria-label",
    "aria-placeholder",
    "aria-roledescription",
    "aria-valuetext",
    "label",
    "placeholder",
    "title",
];

/// Searches a page for words outside the square brackets. Returns each piece of
/// text that contains one of those words.
pub fn untranslated_text(page: &str) -> Vec<&str> {
    let mut text: Vec<_> = page.split(['<', '>']).step_by(2).collect();

    for name in ATTRIBUTES_WITH_WORDS {
        let start = format!(" {name}=\"");
        let values = page.split(&start).skip(1);
        text.extend(values.filter_map(|value| value.split('"').next()));
    }

    text.retain(|text| has_letter_outside_brackets(text));
    text
}

fn has_letter_outside_brackets(text: &str) -> bool {
    let mut outside_brackets = text.split(['[', ']']).step_by(2);
    outside_brackets.any(|part| part.contains(char::is_alphabetic))
}
