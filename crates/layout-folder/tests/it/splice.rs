//! Setting one attribute value changes those bytes and no others.

use layout_folder::{Document, ElementId, Error};

use crate::support::{LOCATIONS, doc};

/// The first `location` element of the made-up places file.
fn first_location(document: &Document) -> ElementId {
    let root = document.root();
    let locations = document.child_named(root, "locations").expect("locations");
    document
        .child_named(locations, "location")
        .expect("location")
}

#[test]
fn only_the_bytes_of_the_value_change() {
    let document = doc(LOCATIONS);
    let old = document.as_bytes().to_vec();
    let location = first_location(&document);
    let range = document.attribute_range(location, "name").expect("name");

    let new = document
        .set_attributes(&[(location, "name", "Garage")])
        .expect("set");

    assert_eq!(&new[..range.start], &old[..range.start]);
    assert_eq!(&new[range.start..range.start + 6], b"Garage");
    assert_eq!(&new[range.start + 6..], &old[range.end..]);
}

#[test]
fn the_document_itself_is_not_changed_by_a_splice() {
    let document = doc(LOCATIONS);
    let before = document.as_bytes().to_vec();
    let location = first_location(&document);
    document
        .set_attributes(&[(location, "name", "Garage")])
        .expect("set");
    assert_eq!(document.as_bytes(), before);
}

#[test]
fn reading_the_new_bytes_gives_the_new_value_and_leaves_the_other_attributes() {
    let document = doc(LOCATIONS);
    let location = first_location(&document);
    let new = document
        .set_attributes(&[(location, "name", "Garage")])
        .expect("set");

    let again = Document::parse("t.xml", new).expect("still well-formed");
    let location_again = first_location(&again);
    assert_eq!(
        again
            .attribute(location_again, "name")
            .expect("reads")
            .as_deref(),
        Some("Garage")
    );
    for name in ["id", "comment", "ops", "dir", "switchList", "futureSetting"] {
        assert_eq!(
            again.raw_attribute(location_again, name),
            document.raw_attribute(location, name),
            "{name}"
        );
    }
}

#[test]
fn a_value_is_escaped_for_the_quote_the_attribute_uses() {
    let document = doc("<a d=\"1\" s='1'/>");
    let a = document.root();

    let double = document
        .set_attributes(&[(a, "d", "x & <y> \"q\" 'p'")])
        .expect("set");
    assert_eq!(double, b"<a d=\"x &amp; &lt;y> &quot;q&quot; 'p'\" s='1'/>");
    let single = document
        .set_attributes(&[(a, "s", "x & <y> \"q\" 'p'")])
        .expect("set");
    assert_eq!(
        single,
        b"<a d=\"1\" s='x &amp; &lt;y> \"q\" &apos;p&apos;'/>"
    );
}

#[test]
fn line_breaks_and_tabs_in_a_value_are_kept_as_character_references() {
    let document = doc("<a d=\"1\"/>");
    let a = document.root();
    let new = document
        .set_attributes(&[(a, "d", "x\r\ny\tz")])
        .expect("set");
    assert_eq!(new, b"<a d=\"x&#13;&#10;y&#9;z\"/>");
    let again = Document::parse("t.xml", new).expect("well-formed");
    let value = again.attribute(again.root(), "d").expect("reads");
    assert_eq!(value.as_deref(), Some("x\r\ny\tz"));
}

#[test]
fn setting_the_value_an_attribute_already_has_changes_nothing() {
    let document = doc("<a d=\"&#x41;\"/>");
    let a = document.root();
    let new = document.set_attributes(&[(a, "d", "A")]).expect("set");
    assert_eq!(new, document.as_bytes());
}

#[test]
fn a_missing_attribute_is_added_after_the_last_one() {
    let document = doc("<r><a d=\"1\" e='2' /><b/><c></c></r>");
    let root = document.root();
    let [a, b, c] = ["a", "b", "c"].map(|n| document.child_named(root, n).expect(n));
    assert_eq!(
        document.set_attributes(&[(a, "f", "3")]).expect("set"),
        b"<r><a d=\"1\" e='2' f=\"3\" /><b/><c></c></r>"
    );
    assert_eq!(
        document.set_attributes(&[(b, "f", "3")]).expect("set"),
        b"<r><a d=\"1\" e='2' /><b f=\"3\"/><c></c></r>"
    );
    assert_eq!(
        document.set_attributes(&[(c, "f", "3")]).expect("set"),
        b"<r><a d=\"1\" e='2' /><b/><c f=\"3\"></c></r>"
    );
}

#[test]
fn an_element_that_is_not_in_the_document_is_refused() {
    let document = doc("<a d=\"1\"/>");
    let other = doc("<a><b/><b/><b/></a>");
    let stranger = other.children(other.root()).get(2).copied().expect("b");
    let result = document.set_attributes(&[(stranger, "d", "2")]);
    assert!(matches!(result, Err(Error::NoSuchElement)));
}

#[test]
fn an_id_from_another_document_never_changes_an_element_of_this_one() {
    // The third element of the other document has an id that is a valid place here too.
    let other = doc("<a><b/><b/></a>");
    let stranger = other.children(other.root())[1];
    let document = doc("<a><b d=\"1\"/><b d=\"2\"/><b d=\"3\"/></a>");
    let before = document.as_bytes().to_vec();
    let result = document.set_attributes(&[(stranger, "d", "9")]);
    assert_eq!(result, Err(Error::NoSuchElement));
    assert_eq!(document.as_bytes(), before);
    // Read access gives nothing for it either.
    assert_eq!(document.element_name(stranger), None);
    assert_eq!(document.raw_attribute(stranger, "d"), None);
}

#[test]
fn a_name_xml_cannot_carry_for_an_attribute_is_refused_and_nothing_changes() {
    let document = doc("<a x=\"1\"/>");
    for name in ["", "1a", "a b", "a=\"1\"", "a>"] {
        let result = document.set_attributes(&[(document.root(), name, "v")]);
        assert!(
            matches!(&result, Err(Error::BadAttributeName { name: given }) if given == name),
            "{name:?} gave {result:?}"
        );
        assert_eq!(document.as_bytes(), b"<a x=\"1\"/>");
    }
}

#[test]
fn several_changes_are_made_in_one_call_wherever_they_are() {
    let document = doc("<r><a d=\"1\" e='2'/><b f=\"3\"></b><c/></r>");
    let [a, b, c] = ["a", "b", "c"].map(|n| document.child_named(document.root(), n).expect(n));
    // Given out of order, with two added to one element and one that is not changed.
    let new = document
        .set_attributes(&[
            (c, "g", "7"),
            (b, "f", "30"),
            (a, "e", "2"),
            (c, "h", "8"),
            (a, "d", "10"),
        ])
        .expect("set");
    assert_eq!(
        new,
        b"<r><a d=\"10\" e='2'/><b f=\"30\"></b><c g=\"7\" h=\"8\"/></r>"
    );
}

#[test]
fn no_changes_give_the_bytes_as_they_are() {
    let document = doc("<a d=\"1\"/>");
    assert_eq!(
        document.set_attributes(&[]).expect("set"),
        document.as_bytes()
    );
}

#[test]
fn two_changes_to_one_attribute_of_one_element_are_refused() {
    let document = doc("<r><a d=\"1\"/><b d=\"1\"/></r>");
    let [a, b] = ["a", "b"].map(|n| document.child_named(document.root(), n).expect(n));
    let result = document.set_attributes(&[(a, "d", "2"), (b, "d", "2"), (a, "d", "3")]);
    assert_eq!(
        result,
        Err(Error::DuplicateChange {
            attribute: "d".to_string()
        })
    );
    // Two new attributes of the same name are the same mistake.
    let result = document.set_attributes(&[(a, "n", "2"), (a, "n", "3")]);
    assert!(matches!(result, Err(Error::DuplicateChange { .. })));
}

#[test]
fn one_bad_change_changes_nothing() {
    let document = doc("<r><a d=\"1\"/><b d=\"1\"/></r>");
    let [a, b] = ["a", "b"].map(|n| document.child_named(document.root(), n).expect(n));
    let result = document.set_attributes(&[(a, "d", "2"), (b, "d", "bad\u{0}")]);
    assert!(matches!(result, Err(Error::BadNewValue { .. })));
    assert_eq!(document.as_bytes(), b"<r><a d=\"1\"/><b d=\"1\"/></r>");
}

#[test]
fn a_character_xml_cannot_carry_is_refused() {
    let document = doc("<a d=\"1\"/>");
    let a = document.root();
    for bad in ["a\u{0}b", "a\u{1}b", "a\u{fffe}b"] {
        let result = document.set_attributes(&[(a, "d", bad)]);
        assert!(matches!(result, Err(Error::BadNewValue { .. })), "{bad:?}");
    }
}

#[test]
fn a_file_that_starts_with_a_byte_order_mark_is_changed_in_exactly_the_value() {
    // The mark is three bytes that quick-xml skips without counting; every range after it
    // must still be right.
    let text = "\u{feff}<?xml version=\"1.0\"?>\r\n<a x=\"1\" y='two'><b z=\"3\"/></a>";
    let document = doc(text);
    let root = document.root();
    let b = document.child_named(root, "b").expect("b");

    let range = document.attribute_range(b, "z").expect("range");
    assert_eq!(&text.as_bytes()[range.clone()], b"3");

    let new = document.set_attributes(&[(b, "z", "9&")]).expect("set");
    let mut expected = text.as_bytes().to_vec();
    expected.splice(range, *b"9&amp;");
    assert_eq!(new, expected);
    assert_eq!(&new[..3], "\u{feff}".as_bytes());

    let new = document.set_attributes(&[(root, "y", "2")]).expect("set");
    assert_eq!(new, text.replace("'two'", "'2'").into_bytes());
}

#[test]
fn an_attribute_name_may_start_with_an_underscore_and_hold_dashes_dots_and_a_prefix() {
    let document = doc("<a xmlns:p=\"urn:x\" x=\"1\"/>");
    for name in ["_x", "x-y.z_1", "p:y"] {
        let bytes = document
            .set_attributes(&[(document.root(), name, "v")])
            .expect("a name XML can carry");
        let expected = format!("<a xmlns:p=\"urn:x\" x=\"1\" {name}=\"v\"/>");
        assert_eq!(String::from_utf8(bytes).expect("UTF-8"), expected);
    }
}

#[test]
fn an_attribute_name_xml_cannot_read_back_is_refused() {
    let document = doc("<a x=\"1\"/>");
    for name in [":x", "a:", "a:b:c", "p:-x", "p:1x"] {
        let refused = document.set_attributes(&[(document.root(), name, "v")]);
        assert!(
            matches!(refused, Err(layout_folder::Error::BadAttributeName { .. })),
            "{name} is not a name a file can be read back with"
        );
    }
}
