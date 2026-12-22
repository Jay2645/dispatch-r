//! These tests split road numbers from layouts with different settings.

use std::num::NonZeroU8;

use dispatchrr_equipment::CopyForm::{Parentheses, Plain};
use dispatchrr_equipment::{CopyForm, RoadNumber, RoadNumberSettings, code_in_comment};

// Road numbers are separated by spaces here.
const SPLIT: &str = "12345-0042 12345-0042-1 -0042 X-12-0042 12-0042-0043 3150-1 X-12-10 3150-(1)";
const NO_CODE: &str = "1234 1234-0042-X 1234-0042-1-X 1234-0042- 1234-00421 1234-042 1234-é42 \
                       1234-\u{660}\u{661} 12-0042-0043-0044";
const NO_COPY: &str = "-1 3150-0 3150-01 3150- 3150-1a 3150-é 3150-(1)";
const NO_WRAPPED_COPY: &str = "-(1) 3150-(0) 3150-(01) 3150-() 3150-(1 3150-1) 3150-1";

// Zero digits means the layout has no codes after its road numbers.
fn settings(code_digits: u8, copy_form: CopyForm) -> RoadNumberSettings {
    RoadNumberSettings {
        code_digits: NonZeroU8::new(code_digits),
        copy_form,
    }
}

fn parts(base: &str, code: &str, item_number: &str, copy_number: &str) -> RoadNumber {
    let part = |text: &str| (!text.is_empty()).then(|| text.to_owned());
    RoadNumber {
        base: base.to_owned(),
        code: part(code),
        item_number: part(item_number),
        copy_number: part(copy_number),
    }
}

fn put_together(number: RoadNumber, form: CopyForm) -> String {
    let copy_number = match form {
        Plain => number.copy_number,
        Parentheses => number.copy_number.map(|copy| format!("({copy})")),
    };

    [number.code, number.item_number, copy_number]
        .into_iter()
        .flatten()
        .fold(number.base, |text, part| text + "-" + &part)
}

#[test]
fn a_label_code_and_item_number_are_split_off() {
    let cases = [
        ("12345-0042", parts("12345", "0042", "", "")),
        ("12345-0042-1", parts("12345", "0042", "1", "")),
        ("-0042", parts("", "0042", "", "")),
        ("X-12-0042", parts("X-12", "0042", "", "")),
        ("Zoë 7-0042", parts("Zoë 7", "0042", "", "")),
        ("12-0042-0043", parts("12", "0042", "0043", "")),
    ];

    for (text, expected) in cases {
        assert_eq!(RoadNumber::read(text, settings(4, Plain)), expected);
    }
}

#[test]
fn text_that_does_not_fit_a_code_stays_in_the_base_number() {
    for text in NO_CODE.split_whitespace() {
        let number = RoadNumber::read(text, settings(4, Parentheses));
        assert_eq!(number, parts(text, "", "", ""));
    }
}

#[test]
fn a_copy_number_is_split_off() {
    let cases = [
        ("3150-1", 0, Plain, parts("3150", "", "", "1")),
        ("X-12-10", 4, Plain, parts("X-12", "", "", "10")),
        ("3150-(1)", 4, Parentheses, parts("3150", "", "", "1")),
    ];

    for (text, code_digits, form, expected) in cases {
        let number = RoadNumber::read(text, settings(code_digits, form));
        assert_eq!(number, expected);
    }
}

#[test]
fn text_that_does_not_fit_a_copy_number_stays_in_the_base_number() {
    for (form, misfits) in [(Plain, NO_COPY), (Parentheses, NO_WRAPPED_COPY)] {
        for text in misfits.split_whitespace() {
            let number = RoadNumber::read(text, settings(0, form));
            assert_eq!(number, parts(text, "", "", ""));
        }
    }
}

#[test]
fn the_parts_put_back_together_give_the_original_text() {
    let examples = [SPLIT, NO_CODE, NO_COPY, NO_WRAPPED_COPY].join(" ");
    let long = format!("3150-{}", "9".repeat(100));

    for (code_digits, form) in [(0, Plain), (4, Plain), (4, Parentheses)] {
        for text in examples.split_whitespace().chain(["", "Zoë 7-0042", &long]) {
            let number = RoadNumber::read(text, settings(code_digits, form));
            assert_eq!(put_together(number, form), text);
        }
    }
}

#[test]
fn a_comment_can_start_with_a_code() {
    let four = NonZeroU8::new(4).unwrap();

    for comment in ["0042", "0042 needs a coupler", "0042-1", "0042é"] {
        assert_eq!(code_in_comment(comment, four), Some("0042"));
    }

    for comment in ["", "00421", "042 red", " 0042", "red 0042", "é042"] {
        assert_eq!(code_in_comment(comment, four), None);
    }
}
