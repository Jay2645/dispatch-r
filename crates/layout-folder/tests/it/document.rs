//! A document keeps every byte of its file and tells where each attribute value is.

use layout_folder::{Document, Error};

use crate::support::{LOCATIONS, doc};

fn parse(text: &str) -> Result<Document, Error> {
    Document::parse("t.xml", text.as_bytes().to_vec())
}

fn assert_round_trip(text: &str) {
    let document = parse(text).expect("well-formed");
    assert_eq!(document.as_bytes(), text.as_bytes());
}

#[test]
fn the_made_up_places_file_comes_back_byte_for_byte() {
    assert_round_trip(LOCATIONS);
}

#[test]
fn a_stylesheet_line_a_document_type_line_and_comments_are_kept() {
    let text = "<?xml version=\"1.0\"?>\n<?xml-stylesheet type=\"text/xsl\" href=\"a.xsl\"?>\n\
<!DOCTYPE operations-config SYSTEM \"../xml/DTD/x.dtd\">\n<!-- first -->\n<operations-config>\n\
<!-- inside --></operations-config>\n<!-- after -->\n";
    assert_round_trip(text);
}

#[test]
fn a_document_type_with_an_internal_subset_is_kept() {
    assert_round_trip("<!DOCTYPE a [ <!ENTITY e \"x\"> ]>\n<a b=\"1\"/>\n");
}

#[test]
fn crlf_mixed_line_ends_and_no_final_newline_are_kept() {
    assert_round_trip("<a>\r\n<b x=\"1\"/>\n<c\r\n   y=\"2\"\r\n/>\r\n</a>");
}

#[test]
fn single_quotes_entities_and_html_in_a_comment_are_kept() {
    assert_round_trip(
        "<a c='it&apos;s &amp; \"fine\"' d=\"&lt;html&gt;&lt;b&gt;x&lt;/b&gt;&lt;/html&gt;\" e=\"&#x41;&#66;\"/>",
    );
}

#[test]
fn a_leading_byte_order_mark_is_kept() {
    assert_round_trip("\u{feff}<a x=\"1\"/>");
}

#[test]
fn unknown_elements_and_attributes_are_visible_to_a_caller() {
    let document = doc(LOCATIONS);
    let root = document.root();
    let locations = document.child_named(root, "locations").expect("locations");
    let first = document
        .children(locations)
        .first()
        .copied()
        .expect("a location");

    let names: Vec<&str> = document.attributes(first).map(|a| a.name).collect();
    assert_eq!(
        names,
        [
            "id",
            "name",
            "comment",
            "ops",
            "dir",
            "switchList",
            "futureSetting"
        ]
    );
    assert_eq!(document.raw_attribute(first, "futureSetting"), Some("keep"));
    let unknown = document
        .child_named(first, "futureThing")
        .expect("unknown element");
    assert_eq!(document.raw_attribute(unknown, "someAttribute"), Some("1"));
}

#[test]
fn a_raw_value_keeps_its_entities_and_a_decoded_value_resolves_them() {
    let document = doc("<a c=\"x &amp;amp; &lt;i&gt; &#65;\"/>");
    let a = document.root();
    assert_eq!(
        document.raw_attribute(a, "c"),
        Some("x &amp;amp; &lt;i&gt; &#65;")
    );
    let decoded = document.attribute(a, "c").expect("decodes");
    assert_eq!(decoded.as_deref(), Some("x &amp; <i> A"));
}

#[test]
fn an_undefined_entity_in_a_value_is_an_error_not_a_guess() {
    let document = doc("<a c=\"&nbsp;\"/>");
    let a = document.root();
    assert!(matches!(
        document.attribute(a, "c"),
        Err(Error::Malformed { .. })
    ));
}

#[test]
fn the_range_of_a_value_is_the_bytes_between_its_quotes() {
    let text = "<a x=\"one\" y='two' z = \"three\"\r\n w=\"\"/>";
    let document = doc(text);
    let a = document.root();
    for (name, expected) in [("x", "one"), ("y", "two"), ("z", "three"), ("w", "")] {
        let range = document
            .attribute_range(a, name)
            .expect("attribute is there");
        assert_eq!(&text[range], expected, "attribute {name}");
    }
    assert_eq!(document.attribute_range(a, "missing"), None);
}

#[test]
fn an_attribute_with_an_xml_prefix_is_found_by_its_whole_name() {
    let document = doc("<a xmlns:xsi=\"u\" xsi:noNamespaceSchemaLocation=\"http://x/y.xsd\"/>");
    let a = document.root();
    assert_eq!(
        document.raw_attribute(a, "xsi:noNamespaceSchemaLocation"),
        Some("http://x/y.xsd")
    );
}

#[test]
fn text_of_an_element_is_decoded_and_an_element_with_children_has_none() {
    let document = doc("<a><b num=\"1\">Fire &amp; Ice</b><c><d/></c><e/></a>");
    let a = document.root();
    let [b, c, e] = [
        document.child_named(a, "b").expect("b"),
        document.child_named(a, "c").expect("c"),
        document.child_named(a, "e").expect("e"),
    ];
    assert_eq!(
        document.text(b).expect("text").as_deref(),
        Some("Fire & Ice")
    );
    assert_eq!(document.text(c).expect("text"), None);
    assert_eq!(document.text(e).expect("text"), None);
}

#[test]
fn children_and_parents_follow_document_order() {
    let document = doc("<a><b/><c><b/></c><b/></a>");
    let a = document.root();
    assert_eq!(document.children_named(a, "b").count(), 2);
    let c = document.child_named(a, "c").expect("c");
    let inner = document.children(c).first().copied().expect("inner b");
    assert_eq!(document.parent(inner), Some(c));
    assert_eq!(document.parent(a), None);
    assert_eq!(document.element_name(inner), Some("b"));
}

#[test]
fn text_that_is_not_well_formed_is_an_error_naming_the_file() {
    for text in [
        "",
        "plain text",
        "<a>",
        "<a></b>",
        "<a x=\"1\" x=\"2\"/>",
        "<a x=1/>",
        "<a/><b/>",
        "<a x=\"1/>",
    ] {
        let result = parse(text);
        assert!(
            matches!(&result, Err(Error::Malformed { file, .. }) if file == "t.xml"),
            "{text:?} gave {result:?}"
        );
    }
}

#[test]
fn tags_and_text_the_xml_rules_forbid_are_refused() {
    // A nameless attribute, two attributes with no space between them, a stray slash inside a
    // tag, text after the root element and a CDATA section after it.
    for text in [
        "<a =\"1\"/>",
        "<a x=\"1\"y=\"2\"/>",
        "<a / x=\"1\"></a>",
        "<a x=\"1\"/>&amp;",
        "<a/><![CDATA[x]]>",
    ] {
        let result = parse(text);
        assert!(
            matches!(&result, Err(Error::Malformed { file, .. }) if file == "t.xml"),
            "{text:?} gave {result:?}"
        );
    }
}

#[test]
fn a_problem_says_which_line_it_was_found_on() {
    let result = parse("<a>\n  <b x=1/>\n</a>");
    assert!(
        matches!(&result, Err(Error::Malformed { offset: Some(offset), .. }) if (4..=13).contains(offset)),
        "{result:?}"
    );
}

#[test]
fn text_holding_a_comment_is_refused_not_cut() {
    let document = doc("<a><b>x<!--c--></b></a>");
    let b = document.child_named(document.root(), "b").expect("b");
    let result = document.text(b);
    assert!(
        matches!(&result, Err(Error::Malformed { .. })),
        "{result:?}"
    );
}

#[test]
fn bytes_that_are_not_utf8_are_an_error() {
    let result = Document::parse("t.xml", vec![b'<', b'a', b'/', b'>', 0xff]);
    assert!(matches!(result, Err(Error::NotUtf8 { .. })));
}

#[test]
fn a_less_than_sign_inside_an_attribute_value_is_not_well_formed() {
    let result = parse("<a x=\"1 < 2\"/>");
    assert!(
        matches!(&result, Err(Error::Malformed { file, .. }) if file == "t.xml"),
        "{result:?}"
    );
}

#[test]
fn a_document_gives_the_name_errors_use_for_its_file() {
    let document = Document::parse("locations.xml", b"<a/>".to_vec()).expect("well-formed");
    assert_eq!(document.name(), "locations.xml");
}

#[test]
fn an_element_id_shows_its_place_in_document_order_only() {
    let document = doc("<a><b/><c/></a>");
    let root = document.root();
    let children = document.children(root);
    assert_eq!(format!("{root:?}"), "ElementId(0)");
    assert_eq!(format!("{:?}", children[0]), "ElementId(1)");
    assert_eq!(format!("{:?}", children[1]), "ElementId(2)");
}

#[test]
fn a_closing_tag_with_a_prefix_has_to_name_the_element_it_closes() {
    assert!(parse("<p:a x=\"1\"><p:b/></p:a>").is_ok());
    for text in ["<p:a></a>", "<p:a></q:a>", "<a></p:a>", "<p:a></p:b>"] {
        let result = parse(text);
        assert!(
            matches!(&result, Err(Error::Malformed { .. })),
            "{text:?} gave {result:?}"
        );
    }
}

#[test]
fn text_before_or_after_the_root_element_is_refused_and_blank_space_is_not() {
    for text in ["<a/>stray", "stray<a/>", "<a/>\nstray\n"] {
        let result = parse(text);
        assert!(
            matches!(&result, Err(Error::Malformed { .. })),
            "{text:?} gave {result:?}"
        );
    }
    assert!(parse("\n <a/> \r\n\t").is_ok());
}

#[test]
fn a_problem_names_the_byte_it_was_found_at_counting_bytes_not_characters() {
    // The tokenizer reports the invalid attribute at line 2, column 3 (characters, from 1). Line 1
    // is "<a>", a letter of two bytes and a line feed: 6 bytes. So the problem is at byte 6 + 2.
    let result = parse("<a>\u{e9}\n<b x=1/>\n</a>");
    assert!(
        matches!(&result, Err(Error::Malformed { offset: Some(8), reason, .. }) if reason.contains("2:3")),
        "{result:?}"
    );
}
