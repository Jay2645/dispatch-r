//! These tests read good settings files and files with a mistake.

use std::num::NonZeroU8;

use dispatchrr_equipment::{CopyForm, LabelCodes, LayoutSettings, PlaceSettings, Role};
use dispatchrr_equipment_server::read_settings;

const FOUR: NonZeroU8 = NonZeroU8::MIN.saturating_add(3);
const FIVE: NonZeroU8 = NonZeroU8::MIN.saturating_add(4);

const NO_CODES: &str = "label_codes = 'none'\ncopy_numbers = 'plain'\n";

#[test]
fn every_setting_is_read() {
    let text = r#"
        label_codes = { after_road_number = 4 } # A comment
        copy_numbers = "parentheses"
        [places.1]
        role = "layout"
        [places.2]
        role = "storage"
        label_codes = { in_comment = 5 }
        [places.3]
        role = "shop"
        label_codes = "none"
        [places.4]
        [places.3s1]
        role = "fault"
        [places.3s2]
        role = "stage"
    "#;
    let place = |id: &str, role, label_codes| (id.to_owned(), PlaceSettings { role, label_codes });

    let expected = LayoutSettings {
        label_codes: LabelCodes::AfterRoadNumber(FOUR),
        copy_form: CopyForm::Parentheses,
        places: [
            place("1", Some(Role::Layout), None),
            place("2", Some(Role::Storage), Some(LabelCodes::InComment(FIVE))),
            place("3", Some(Role::Shop), Some(LabelCodes::Unused)),
            place("4", None, None),
            place("3s1", Some(Role::Fault), None),
            place("3s2", Some(Role::Stage), None),
        ]
        .into(),
    };
    assert_eq!(read_settings(text), Ok(expected));
}

#[test]
fn a_layout_can_have_no_label_codes() {
    let settings = read_settings(NO_CODES).unwrap();
    assert_eq!(settings.label_codes, LabelCodes::Unused);
    assert_eq!(settings.copy_form, CopyForm::Plain);
}

#[test]
fn a_mistake_gives_its_line_and_the_problem() {
    let cases = [
        ("label_code = 'none'", 3, "unknown field `label_code`"),
        ("code_digits = 4", 3, "unknown field `code_digits`"),
        ("[locations.1]", 3, "unknown field `locations`"),
        ("[places.1]\nroll = 'shop'", 4, "unknown field `roll`"),
        ("[places.1]\nrole = 'repair'", 4, "unknown variant `repair`"),
        ("[places.1]\n\n[places.1]", 5, "duplicate key"),
    ];

    for (mistake, line, problem) in cases {
        let error = read_settings(&format!("{NO_CODES}{mistake}")).unwrap_err();
        assert_eq!(error.line, line, "{error}");
        assert!(error.problem.starts_with(problem), "{error}");
        assert_eq!(error.to_string(), format!("line {line}: {}", error.problem));
    }
}

#[test]
fn a_value_spelled_with_hyphens_is_refused_and_the_spelling_to_use_is_given() {
    let cases = [
        (
            "{ after-road-number = 4 }",
            "`after-road-number`",
            "`after_road_number`",
        ),
        ("{ in-comment = 4 }", "`in-comment`", "`in_comment`"),
    ];

    for (codes, typed, spelling) in cases {
        let text = format!("copy_numbers = 'plain'\nlabel_codes = {codes}");
        let error = read_settings(&text).unwrap_err();
        assert_eq!(error.line, 2, "{error}");
        assert!(error.problem.contains(typed), "{error}");
        assert!(error.problem.contains(spelling), "{error}");
    }
}

#[test]
fn label_codes_need_one_place_and_a_number_of_digits() {
    let cases = [
        ("{ in_comment = 0 }", "invalid value: integer `0`"),
        ("{ in_comment = 256 }", "invalid value: integer `256`"),
        ("{ in_comments = 4 }", "unknown variant `in_comments`"),
        (
            "{ in_comment = 4, after_road_number = 4 }",
            "wanted exactly 1",
        ),
        ("'in_comment'", "invalid type"),
    ];

    for (codes, problem) in cases {
        let text = format!("copy_numbers = 'plain'\nlabel_codes = {codes}");
        let error = read_settings(&text).unwrap_err();
        assert_eq!(error.line, 2, "{error}");
        assert!(error.problem.starts_with(problem), "{error}");
    }
}

#[test]
fn a_missing_setting_is_named_and_gives_the_first_line() {
    let cases = [
        ("\ncopy_numbers = 'plain'", "missing field `label_codes`"),
        ("\nlabel_codes = 'none'", "missing field `copy_numbers`"),
    ];

    for (text, problem) in cases {
        let error = read_settings(text).unwrap_err();
        assert_eq!((error.line, error.problem.as_str()), (1, problem));
    }
}
