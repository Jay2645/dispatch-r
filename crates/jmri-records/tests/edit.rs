//! Tests `Edits` by changing XML files. Each test checks every byte of the new
//! text against the text we expect. The files in `tests/layouts` were saved by
//! [JMRI](https://www.jmri.org/).

use std::path::Path;

use jmri_records::roxmltree::{self, Document, Node};
use jmri_records::{EditError, Edits, NewElement, parse_xml};
use walkdir::WalkDir;

const CARS: &str = include_str!("layouts/sample.jmri/operations/OperationsCarRoster.xml");

/// The first element with this name.
fn find<'a, 'input>(document: &'a Document<'input>, name: &str) -> Option<Node<'a, 'input>> {
    let mut elements = document.descendants();
    elements.find(|node| node.has_tag_name(name))
}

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

/// Removes one entry from a list and then adds the same entry back. Returns the
/// new text of the file.
fn take_out_and_put_back(text: &str, list: &str, index: usize) -> Result<String, EditError> {
    let document = parse_xml(text).map_err(EditError::NotXml)?;
    let mut entries = document
        .descendants()
        .filter(|node| node.has_tag_name(list));
    let Some(entry) = entries.nth(index) else {
        return Ok(text.to_owned());
    };
    let attributes: Vec<(&str, &str)> = entry
        .attributes()
        .map(|attribute| (attribute.name(), attribute.value()))
        .collect();
    let element = NewElement {
        name: list,
        attributes: &attributes,
    };

    let mut edits = Edits::new(&document);
    edits.remove(entry)?;
    let without = edits.apply()?;
    assert_ne!(without, text);

    let shorter = parse_xml(&without).map_err(EditError::NotXml)?;
    let mut edits = Edits::new(&shorter);
    let mut entries = shorter.descendants().filter(|node| node.has_tag_name(list));

    if let Some(next) = entries.nth(index) {
        edits.insert_before(next, &element)?;
    } else {
        // The removed entry was the last entry in the list.
        let parent = find(&shorter, &format!("{list}s"));
        edits.append_child(parent.unwrap_or(shorter.root_element()), &element)?;
    }

    edits.apply()
}

#[test]
fn a_car_or_engine_taken_out_and_put_back_leaves_the_file_as_it_was() {
    let mut tried = std::collections::BTreeMap::new();

    for text in saved_files().unwrap() {
        for list in ["car", "engine"] {
            let document = parse_xml(&text).unwrap();
            let entries = document
                .descendants()
                .filter(|node| node.has_tag_name(list));
            let count = entries.count();

            // Most files hold only one of the two lists.
            let Some(last) = count.checked_sub(1) else {
                continue;
            };
            *tried.entry(list).or_insert(0) += 1;

            for index in [0, count / 2, last] {
                let restored = take_out_and_put_back(&text, list, index).unwrap();
                assert_eq!(restored, text);
            }
        }
    }

    assert_eq!(tried.keys().collect::<Vec<_>>(), [&"car", &"engine"]);
}

fn appended(text: &str) -> Result<String, EditError> {
    let document = parse_xml(text).map_err(EditError::NotXml)?;
    let mut edits = Edits::new(&document);
    let road = NewElement {
        name: "road",
        attributes: &[("name", "PHW")],
    };

    if let Some(roads) = find(&document, "roads") {
        edits.append_child(roads, &road)?;
    }

    edits.apply()
}

#[test]
fn an_empty_list_opens_to_take_its_first_entry() {
    let expected = "<a>\n  <roads>\n    <road name=\"PHW\" />\n  </roads>\n</a>";

    assert_eq!(appended("<a>\n  <roads />\n</a>").unwrap(), expected);
    assert_eq!(appended("<a>\n  <roads></roads>\n</a>").unwrap(), expected);
}

#[test]
fn a_new_line_ends_the_way_the_other_lines_end() {
    assert_eq!(
        appended("<a>\r\n  <roads />\r\n</a>").unwrap(),
        "<a>\r\n  <roads>\r\n    <road name=\"PHW\" />\r\n  </roads>\r\n</a>"
    );
}

#[test]
fn a_file_on_one_line_stays_on_one_line() {
    assert_eq!(
        appended("<a><roads><road name=\"ACL\" /></roads></a>").unwrap(),
        "<a><roads><road name=\"ACL\" /><road name=\"PHW\" /></roads></a>"
    );
}

#[test]
fn a_new_value_on_a_removed_element_is_refused() {
    let document = parse_xml("<a>\n  <car id=\"1\" />\n</a>").unwrap();
    let mut edits = Edits::new(&document);
    edits.remove(find(&document, "car").unwrap()).unwrap();
    edits
        .set_attribute(find(&document, "car").unwrap(), "id", "2")
        .unwrap();

    assert!(matches!(edits.apply(), Err(EditError::Overlap)));
}

#[test]
fn an_element_inside_a_line_is_added_and_removed_in_place() {
    let document = parse_xml("<a><b /><c /></a>").unwrap();
    let element = NewElement {
        name: "d",
        attributes: &[],
    };
    let mut edits = Edits::new(&document);
    edits
        .insert_before(find(&document, "c").unwrap(), &element)
        .unwrap();
    edits.remove(find(&document, "b").unwrap()).unwrap();

    assert_eq!(edits.apply().unwrap(), "<a><d /><c /></a>");
}

#[test]
fn an_entry_name_that_would_add_markup_is_refused() {
    let document = parse_xml("<a><b /></a>").unwrap();
    let child = find(&document, "b").unwrap();
    let bad_tag = NewElement {
        name: "car /><car",
        attributes: &[],
    };
    let bad_attribute = NewElement {
        name: "car",
        attributes: &[("id=\"1\" x", "2")],
    };

    for element in [bad_tag, bad_attribute] {
        let mut edits = Edits::new(&document);
        let appended = edits.append_child(document.root_element(), &element);
        let inserted = edits.insert_before(child, &element);

        assert!(matches!(appended, Err(EditError::BadName(_))));
        assert!(matches!(inserted, Err(EditError::BadName(_))));
        assert_eq!(edits.apply().unwrap(), "<a><b /></a>");
    }
}

#[test]
fn an_entry_change_on_a_node_that_is_not_an_element_is_refused() {
    let text = "<a><!--x--></a>";
    let document = parse_xml(text).unwrap();
    let comment = document.root_element().first_child().unwrap();
    let element = NewElement {
        name: "b",
        attributes: &[],
    };
    let mut edits = Edits::new(&document);

    for result in [
        edits.remove(comment),
        edits.insert_before(comment, &element),
        edits.append_child(comment, &element),
    ] {
        let message = result.unwrap_err().to_string();
        assert!(message.contains("not an element"), "{message}");
    }

    assert_eq!(edits.apply().unwrap(), text);
}

/// Adds one empty element named `d` as the last child of `b`, this many times.
fn with_children(text: &str, times: usize) -> Result<String, EditError> {
    let document = parse_xml(text).map_err(EditError::NotXml)?;
    let element = NewElement {
        name: "d",
        attributes: &[],
    };
    let mut edits = Edits::new(&document);

    for _ in 0..times {
        if let Some(parent) = find(&document, "b") {
            edits.append_child(parent, &element)?;
        }
    }

    edits.apply()
}

#[test]
fn two_children_added_to_a_parent_inside_a_line_are_both_kept() {
    assert_eq!(
        with_children("<a><b></b></a>", 2).unwrap(),
        "<a><b><d /><d /></b></a>"
    );
}

#[test]
fn a_child_is_indented_like_the_child_before_it() {
    assert_eq!(
        with_children("<a><b>\n      <c />\n</b></a>", 1).unwrap(),
        "<a><b>\n      <c />\n      <d />\n</b></a>"
    );
}

/// Removes the first element named `b`.
fn without_b(text: &str) -> Result<String, EditError> {
    let document = parse_xml(text).map_err(EditError::NotXml)?;
    let mut edits = Edits::new(&document);

    if let Some(element) = find(&document, "b") {
        edits.remove(element)?;
    }

    edits.apply()
}

#[test]
fn removing_an_element_takes_its_children_with_it() {
    assert_eq!(
        without_b("<a>\n  <b>\n    <c />\n  </b>\n</a>").unwrap(),
        "<a>\n</a>"
    );
}

#[test]
fn the_element_after_a_removed_one_stays_on_its_line() {
    assert_eq!(
        without_b("<a>\n  <b /><c />\n</a>").unwrap(),
        "<a>\n  <c />\n</a>"
    );
    assert_eq!(without_b("<a>\r\n  <b />\r\n</a>").unwrap(), "<a>\r\n</a>");
}

#[test]
fn an_empty_list_takes_two_new_entries_at_once() {
    let expected = "<a>\n  <b>\n    <d />\n    <d />\n  </b>\n</a>";

    assert_eq!(with_children("<a>\n  <b />\n</a>", 2).unwrap(), expected);
    assert_eq!(with_children("<a>\n  <b></b>\n</a>", 2).unwrap(), expected);
}

#[test]
fn new_entries_keep_the_order_you_added_them() {
    let document = parse_xml("<a><b /></a>").unwrap();
    let parent = find(&document, "b").unwrap();
    let mut edits = Edits::new(&document);

    for name in ["c", "d"] {
        let element = NewElement {
            name,
            attributes: &[],
        };
        edits.append_child(parent, &element).unwrap();
    }

    assert_eq!(edits.apply().unwrap(), "<a><b><c /><d /></b></a>");
}

#[test]
fn removing_everything_on_a_line_removes_the_line() {
    for text in ["<a>\n  <b /><c />\n</a>", "<a>\n  <b /> <c />\n</a>"] {
        let document = parse_xml(text).unwrap();
        let mut edits = Edits::new(&document);
        edits.remove(find(&document, "c").unwrap()).unwrap();
        edits.remove(find(&document, "b").unwrap()).unwrap();

        assert_eq!(edits.apply().unwrap(), "<a>\n</a>");
    }
}

#[test]
fn removing_an_element_twice_is_refused() {
    let document = parse_xml("<a>\n  <b />\n</a>").unwrap();
    let element = find(&document, "b").unwrap();
    let mut edits = Edits::new(&document);
    edits.remove(element).unwrap();
    edits.remove(element).unwrap();

    assert!(matches!(edits.apply(), Err(EditError::Overlap)));
}

#[test]
fn a_tag_name_that_would_start_other_markup_is_refused() {
    let document = parse_xml("<a></a>").unwrap();

    for name in ["!--x", "?x"] {
        let element = NewElement {
            name,
            attributes: &[],
        };
        let mut edits = Edits::new(&document);
        let result = edits.append_child(document.root_element(), &element);

        assert!(matches!(result, Err(EditError::BadName(_))));
    }
}

#[test]
fn an_element_between_two_removed_ones_stays() {
    let document = parse_xml("<a>\n  <b /><c /><d />\n</a>").unwrap();
    let mut edits = Edits::new(&document);
    edits.remove(find(&document, "b").unwrap()).unwrap();
    edits.remove(find(&document, "d").unwrap()).unwrap();

    assert_eq!(edits.apply().unwrap(), "<a>\n  <c />\n</a>");
}

#[test]
fn a_new_element_can_go_between_two_removed_ones() {
    let document = parse_xml("<a><b /><c /></a>").unwrap();
    let element = NewElement {
        name: "d",
        attributes: &[],
    };
    let mut edits = Edits::new(&document);
    let second = find(&document, "c").unwrap();
    edits.remove(find(&document, "b").unwrap()).unwrap();
    edits.remove(second).unwrap();
    edits.insert_before(second, &element).unwrap();

    assert_eq!(edits.apply().unwrap(), "<a><d /></a>");
}
