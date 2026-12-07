//! Each refusal's message names what the person has to fix.

use layout_folder::Error;

fn assert_names(error: &Error, expected: &[&str]) {
    let message = error.to_string();
    for name in expected {
        assert!(
            message.contains(name),
            "the message {message:?} must name {name:?}"
        );
    }
}

#[test]
fn a_file_that_is_not_utf8_is_named() {
    let error = Error::NotUtf8 {
        file: "locations.xml".to_owned(),
    };
    assert_names(&error, &["locations.xml", "UTF-8"]);
}

#[test]
fn malformed_xml_names_the_file_the_byte_and_the_reason() {
    let error = Error::Malformed {
        file: "locations.xml".to_owned(),
        offset: Some(1234),
        reason: "unclosed tag".to_owned(),
    };
    assert_names(&error, &["locations.xml", "byte 1234", "unclosed tag"]);
}

#[test]
fn malformed_xml_with_no_known_place_names_no_byte() {
    let error = Error::Malformed {
        file: "locations.xml".to_owned(),
        offset: None,
        reason: "unclosed tag".to_owned(),
    };
    assert_names(&error, &["locations.xml", "unclosed tag"]);
    assert!(!error.to_string().contains("byte"), "{error}");
}

#[test]
fn a_change_to_a_missing_element_says_so() {
    assert_names(&Error::NoSuchElement, &["element", "not in the document"]);
}

#[test]
fn a_bad_attribute_name_is_named() {
    let error = Error::BadAttributeName {
        name: "two words".to_owned(),
    };
    assert_names(&error, &["two words", "attribute"]);
}

#[test]
fn a_bad_new_value_names_its_attribute() {
    let error = Error::BadNewValue {
        attribute: "comment".to_owned(),
    };
    assert_names(&error, &["comment", "value"]);
}

#[test]
fn two_changes_to_one_attribute_name_it() {
    let error = Error::DuplicateChange {
        attribute: "length".to_owned(),
    };
    assert_names(&error, &["length", "same element"]);
}
