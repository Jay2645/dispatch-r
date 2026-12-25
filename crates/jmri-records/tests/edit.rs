//! Tests `Edits` by changing XML files. Each test checks every byte of the new
//! text against the text we expect. The files in `tests/layouts` were saved by
//! [JMRI](https://www.jmri.org/).

use std::path::Path;

use jmri_records::roxmltree::{self, Node};
use jmri_records::{EditError, Edits, parse_xml};
use walkdir::WalkDir;

const CARS: &str = include_str!("layouts/sample.jmri/operations/OperationsCarRoster.xml");

/// The text of each XML test file that JMRI saved.
fn saved_files() -> std::io::Result<Vec<String>> {
    let layouts = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/layouts");
    let mut files = Vec::new();

    for entry in WalkDir::new(layouts) {
        let path = entry?.into_path();

        if path.extension().is_some_and(|end| end == "xml") {
            files.push(std::fs::read_to_string(path)?);
        }
    }

    Ok(files)
}

/// Gives every attribute of every element a new value.
fn change_every_value(text: &str, change: impl Fn(&str) -> String) -> Result<String, EditError> {
    let document = parse_xml(text).map_err(EditError::NotXml)?;
    let mut edits = Edits::new(&document);

    for element in document.descendants().filter(Node::is_element) {
        for attribute in element.attributes() {
            // `set_attribute` changes only attributes with no namespace.
            if attribute.namespace().is_none() {
                edits.set_attribute(element, attribute.name(), &change(attribute.value()))?;
            }
        }
    }

    edits.apply()
}

#[test]
fn every_value_that_jmri_saved_is_written_back_the_way_jmri_wrote_it() {
    let files = saved_files().unwrap();
    assert_ne!(files.len(), 0);

    for text in files {
        let longer = change_every_value(&text, |value| format!("{value}x")).unwrap();
        let restored =
            change_every_value(&longer, |value| value.strip_suffix('x').unwrap().to_owned())
                .unwrap();

        assert_eq!(restored, text);
    }
}

#[test]
fn one_new_value_changes_no_other_byte() {
    let document = parse_xml(CARS).unwrap();
    let mut edits = Edits::new(&document);
    let car = document.descendants().find(|node| node.has_tag_name("car"));
    edits.set_attribute(car.unwrap(), "color", "Blue").unwrap();

    let expected = CARS.replacen("color=\"Red\" weight", "color=\"Blue\" weight", 1);
    assert_eq!(edits.apply().unwrap(), expected);
}

#[test]
fn a_missing_attribute_goes_after_the_last_one() {
    let document = parse_xml("<a><car id=\"1\" /><car /></a>").unwrap();
    let mut edits = Edits::new(&document);

    for car in document.root_element().children() {
        edits.set_attribute(car, "color", "Red").unwrap();
    }

    assert_eq!(
        edits.apply().unwrap(),
        "<a><car id=\"1\" color=\"Red\" /><car color=\"Red\" /></a>"
    );
}

#[test]
fn a_value_keeps_its_quote_marks_and_reads_back_as_given() {
    let document = parse_xml("<a one='' two=\"\" />").unwrap();
    let value = "O'Brien \"Bo\" <&>\tfirst\r\nsecond";
    let mut edits = Edits::new(&document);
    edits
        .set_attribute(document.root_element(), "one", value)
        .unwrap();
    edits
        .set_attribute(document.root_element(), "two", value)
        .unwrap();
    let changed = edits.apply().unwrap();

    assert_eq!(
        changed,
        "<a one='O&apos;Brien \"Bo\" &lt;&amp;&gt;&#x9;first&#xD;&#xA;second' \
         two=\"O'Brien &quot;Bo&quot; &lt;&amp;&gt;&#x9;first&#xD;&#xA;second\" />"
    );
    let read = parse_xml(&changed).unwrap();
    assert_eq!(read.root_element().attribute("one"), Some(value));
    assert_eq!(read.root_element().attribute("two"), Some(value));
}

#[test]
fn a_value_that_is_already_there_keeps_its_spelling() {
    let text = "<a road=\"C&#x26;E\" />";
    let document = parse_xml(text).unwrap();
    let mut edits = Edits::new(&document);
    edits
        .set_attribute(document.root_element(), "road", "C&E")
        .unwrap();

    assert_eq!(edits.apply().unwrap(), text);
}

#[test]
fn a_value_that_xml_cannot_hold_is_refused() {
    let document = parse_xml("<a id=\"1\" />").unwrap();
    let mut edits = Edits::new(&document);
    edits
        .set_attribute(document.root_element(), "id", "\u{1}")
        .unwrap();

    let Err(EditError::NotXml(error)) = edits.apply() else {
        panic!("the changes should have been refused");
    };
    assert!(matches!(error, roxmltree::Error::NonXmlChar('\u{1}', _)));
}

#[test]
fn an_element_from_another_document_is_refused() {
    let document = parse_xml("<b id=\"1\" />").unwrap();
    let other = parse_xml("<a id=\"1\" />").unwrap();
    let mut edits = Edits::new(&other);
    let result = edits.set_attribute(document.root_element(), "id", "2");

    assert!(matches!(result, Err(EditError::OtherDocument)));
}

#[test]
fn a_name_that_would_add_markup_is_refused() {
    let document = parse_xml("<a />").unwrap();
    let mut edits = Edits::new(&document);
    let result = edits.set_attribute(document.root_element(), "id=\"1\" x", "2");

    assert!(matches!(result, Err(EditError::BadName(_))));
    assert_eq!(edits.apply().unwrap(), "<a />");
}

#[test]
fn a_second_value_for_the_same_attribute_is_refused() {
    // The element as it is, the first value to set, and the second.
    let cases = [
        ("<a one=\"\" />", "x", "y"),
        ("<a one=\"Red\" />", "Blue", "Red"),
        ("<a />", "x", "y"),
    ];

    for (text, first, second) in cases {
        let document = parse_xml(text).unwrap();
        let mut edits = Edits::new(&document);
        let element = document.root_element();
        edits.set_attribute(element, "one", first).unwrap();
        let result = edits.set_attribute(element, "one", second);

        assert!(matches!(result, Err(EditError::Overlap)));
    }
}

#[test]
fn an_attribute_in_a_namespace_is_left_alone() {
    let cases = [
        (
            "<e xmlns:n=\"u\" n:a=\"c\" />",
            "<e xmlns:n=\"u\" n:a=\"c\" a=\"x\" />",
        ),
        (
            "<e xmlns:n=\"u\" n:a=\"c\" a=\"b\" />",
            "<e xmlns:n=\"u\" n:a=\"c\" a=\"x\" />",
        ),
    ];

    for (text, expected) in cases {
        let document = parse_xml(text).unwrap();
        let mut edits = Edits::new(&document);
        edits
            .set_attribute(document.root_element(), "a", "x")
            .unwrap();

        assert_eq!(edits.apply().unwrap(), expected);
    }
}

#[test]
fn a_node_that_is_not_an_element_is_refused() {
    let text = "<a>\n  <!--x--><car /></a>";
    let document = parse_xml(text).unwrap();
    let mut edits = Edits::new(&document);

    for node in document.root_element().children() {
        if node.is_element() {
            continue;
        }

        let result = edits.set_attribute(node, "color", "Red");
        assert!(result.is_err(), "{node:?}");
    }

    assert_eq!(edits.apply().unwrap(), text);
}

#[test]
fn changes_made_out_of_order_land_where_they_belong() {
    let document = parse_xml("<a one=\"1\" two=\"2\" />").unwrap();
    let mut edits = Edits::new(&document);
    let element = document.root_element();

    for (name, value) in [("two", "b"), ("one", "a"), ("four", "d"), ("three", "c")] {
        edits.set_attribute(element, name, value).unwrap();
    }

    assert_eq!(
        edits.apply().unwrap(),
        "<a one=\"a\" two=\"b\" four=\"d\" three=\"c\" />"
    );
}

#[test]
fn the_name_and_overlap_errors_say_what_went_wrong() {
    let bad_name = EditError::BadName("two words".to_owned()).to_string();
    let overlap = EditError::Overlap.to_string();

    assert!(bad_name.contains("two words"), "{bad_name}");
    assert!(bad_name.contains("cannot be a name in XML"), "{bad_name}");
    assert!(overlap.contains("same part of the file"), "{overlap}");
}
