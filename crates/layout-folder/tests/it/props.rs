//! Property tests over generated well-formed documents: nothing is lost by reading, and a
//! splice changes only the bytes of its target.

use std::fmt::Write as _;

use layout_folder::{Document, ElementId};
use proptest::prelude::*;

/// One attribute as it will be written: a name, the pieces of its value and how it is spaced.
#[derive(Debug, Clone)]
struct Attr {
    value: Vec<Piece>,
    single_quote: bool,
    gap: &'static str,
    around_equals: &'static str,
}

/// A piece of an attribute value, written the way a file might write it.
#[derive(Debug, Clone)]
enum Piece {
    Text(String),
    Entity(&'static str),
}

#[derive(Debug, Clone)]
enum Child {
    Element(Node),
    Text(String),
    Comment(String),
}

#[derive(Debug, Clone)]
struct Node {
    name: String,
    attrs: Vec<Attr>,
    children: Vec<Child>,
    empty_tag: bool,
    tail_space: &'static str,
}

fn attr() -> impl Strategy<Value = Attr> {
    let piece = prop_oneof![
        "[A-Za-z0-9 _.,:;/>()!-]{0,8}".prop_map(Piece::Text),
        prop::sample::select(vec![
            "&amp;", "&lt;", "&quot;", "&apos;", "&#65;", "&#x42;", "&gt;"
        ])
        .prop_map(Piece::Entity),
        Just(Piece::Text("\r\n".into())),
        Just(Piece::Text("\u{e9}\u{4e2d}".into())),
    ];
    (
        prop::collection::vec(piece, 0..4),
        any::<bool>(),
        prop::sample::select(vec![" ", "  ", "\r\n  ", "\t", "\n"]),
        prop::sample::select(vec!["", " ", "\r\n"]),
    )
        .prop_map(|(value, single_quote, gap, around_equals)| Attr {
            value,
            single_quote,
            gap,
            around_equals,
        })
}

fn node() -> impl Strategy<Value = Node> {
    let leaf = element_with(Just(Vec::new()).boxed());
    leaf.prop_recursive(4, 40, 4, |inner| {
        let child = prop_oneof![
            3 => inner.prop_map(Child::Element),
            1 => "[A-Za-z0-9 \r\n]{1,10}".prop_map(Child::Text),
            1 => "[A-Za-z0-9 <>&\"']{0,12}".prop_map(Child::Comment),
        ];
        element_with(prop::collection::vec(child, 0..4).boxed())
    })
}

fn element_with(children: BoxedStrategy<Vec<Child>>) -> impl Strategy<Value = Node> {
    (
        "[A-Za-z_][A-Za-z0-9_-]{0,5}",
        prop::collection::vec(attr(), 0..5),
        children,
        any::<bool>(),
        prop::sample::select(vec!["", " ", "\r\n"]),
    )
        .prop_map(|(name, attrs, children, empty_tag, tail_space)| Node {
            name,
            attrs,
            empty_tag: empty_tag && children.is_empty(),
            children,
            tail_space,
        })
}

fn write_node(node: &Node, out: &mut String) {
    out.push('<');
    out.push_str(&node.name);
    for (index, attr) in node.attrs.iter().enumerate() {
        let quote = if attr.single_quote { '\'' } else { '"' };
        out.push_str(attr.gap);
        let _ = write!(out, "a{index}{0}={0}{quote}", attr.around_equals);
        for piece in &attr.value {
            match piece {
                Piece::Text(text) => out.push_str(&text.replace(quote, "")),
                Piece::Entity(entity) => out.push_str(entity),
            }
        }
        out.push(quote);
    }
    out.push_str(node.tail_space);
    if node.empty_tag {
        out.push_str("/>");
        return;
    }
    out.push('>');
    for child in &node.children {
        match child {
            Child::Element(inner) => write_node(inner, out),
            Child::Text(text) => out.push_str(text),
            Child::Comment(text) => {
                let _ = write!(out, "<!--{}-->", text.replace("--", "-"));
            }
        }
    }
    let _ = write!(out, "</{}>", node.name);
}

/// A whole document: an optional prolog, the root and a trailer.
fn document_text() -> impl Strategy<Value = String> {
    (
        any::<bool>(),
        prop::sample::select(vec!["\n", "\r\n"]),
        node(),
        any::<bool>(),
    )
        .prop_map(|(prolog, eol, root, trailer)| {
            let mut out = String::new();
            if prolog {
                out.push_str("<?xml version=\"1.0\" encoding=\"utf-8\"?>");
                out.push_str(eol);
                out.push_str("<?xml-stylesheet type=\"text/xsl\" href=\"a.xsl\"?>");
                out.push_str(eol);
                out.push_str("<!DOCTYPE root SYSTEM \"x.dtd\">");
                out.push_str(eol);
            }
            write_node(&root, &mut out);
            out.push_str(eol);
            if trailer {
                out.push_str("<!-- end -->\n");
            }
            out
        })
}

/// Every element, in document order, found by walking down from the root.
fn elements(document: &Document) -> Vec<ElementId> {
    let mut found = Vec::new();
    let mut to_visit: Vec<ElementId> = vec![document.root()];
    while let Some(id) = to_visit.pop() {
        found.push(id);
        to_visit.extend(document.children(id).iter().rev());
    }
    found
}

/// What the index says of each element: its name, which element it is in and its attributes.
type Shape = Vec<(String, Option<usize>, Vec<(String, String)>)>;

fn shape(document: &Document) -> Shape {
    let ids = elements(document);
    let place = |id: ElementId| ids.iter().position(|other| *other == id);
    let describe = |id: ElementId| {
        let attributes = document
            .attributes(id)
            .map(|a| (a.name.to_string(), a.raw.to_string()))
            .collect();
        let name = document.element_name(id).unwrap_or_default().to_string();
        (name, document.parent(id).and_then(place), attributes)
    };
    ids.iter().map(|id| describe(*id)).collect()
}

fn count(node: &Node) -> usize {
    let inner = node.children.iter().map(|child| match child {
        Child::Element(inner) => count(inner),
        _ => 0,
    });
    1 + inner.sum::<usize>()
}

proptest! {
    #[test]
    fn reading_then_serializing_is_identical(text in document_text()) {
        let document = Document::parse("p.xml", text.clone().into_bytes()).expect("well-formed");
        prop_assert_eq!(document.as_bytes(), text.as_bytes());
    }

    #[test]
    fn every_attribute_value_is_found_between_its_quotes(text in document_text()) {
        let document = Document::parse("p.xml", text.clone().into_bytes()).expect("well-formed");
        for id in elements(&document) {
            for attribute in document.attributes(id) {
                prop_assert_eq!(&text[attribute.range.clone()], attribute.raw);
                let before = text.as_bytes().get(attribute.range.start - 1).copied();
                let after = text.as_bytes().get(attribute.range.end).copied();
                prop_assert!(matches!(before, Some(b'"' | b'\'')));
                prop_assert_eq!(before, after);
            }
        }
    }

    #[test]
    fn a_splice_changes_only_the_bytes_of_its_target(
        text in document_text(),
        pick in any::<prop::sample::Index>(),
        attribute_pick in any::<prop::sample::Index>(),
        value in "[ -~\\t\\n\\r\\x{e9}\\x{4e2d}]{0,20}",
    ) {
        let document = Document::parse("p.xml", text.clone().into_bytes()).expect("well-formed");
        let with_attributes: Vec<ElementId> = elements(&document)
            .into_iter()
            .filter(|id| document.attributes(*id).next().is_some())
            .collect();
        prop_assume!(!with_attributes.is_empty());
        let element = *pick.get(&with_attributes);
        let names: Vec<String> = document.attributes(element).map(|a| a.name.to_string()).collect();
        let name = attribute_pick.get(&names).clone();
        let range = document.attribute_range(element, &name).expect("range");

        let new = document.set_attributes(&[(element, &name, &value)]).expect("set");

        let old = text.as_bytes();
        let tail = old.len() - range.end;
        prop_assert_eq!(&new[..range.start], &old[..range.start]);
        prop_assert_eq!(&new[new.len() - tail..], &old[range.end..]);
        let again = Document::parse("p.xml", new).expect("still well-formed");
        // The ids of the old document are not the new one's: the same place is the same element.
        let place = elements(&document).iter().position(|id| *id == element).expect("place");
        let element_again = *elements(&again).get(place).expect("element");
        let read = again.attribute(element_again, &name).expect("reads");
        prop_assert_eq!(read.as_deref(), Some(value.as_str()));
        // Nothing else changed: the same elements, and the same attributes but this one.
        let mut before = shape(&document);
        let mut after = shape(&again);
        for list in [&mut before, &mut after] {
            let entry = list.get_mut(place).expect("element");
            entry.2.retain(|(n, _)| *n != name);
        }
        prop_assert_eq!(before, after);
    }

    #[test]
    fn a_new_attribute_is_added_and_nothing_else_changes(
        text in document_text(),
        pick in any::<prop::sample::Index>(),
        value in "[ -~]{0,10}",
    ) {
        let document = Document::parse("p.xml", text.into_bytes()).expect("well-formed");
        let all = elements(&document);
        let place = pick.index(all.len());
        let element = *all.get(place).expect("element");
        let new = document.set_attributes(&[(element, "added", &value)]).expect("set");
        let again = Document::parse("p.xml", new).expect("still well-formed");
        let element_again = *elements(&again).get(place).expect("element");
        let read = again.attribute(element_again, "added").expect("reads");
        prop_assert_eq!(read.as_deref(), Some(value.as_str()));
        let mut before = shape(&document);
        let mut after = shape(&again);
        after.get_mut(place).expect("element").2.retain(|(n, _)| n != "added");
        before.get_mut(place).expect("element").2.retain(|(n, _)| n != "added");
        prop_assert_eq!(before, after);
    }

    #[test]
    fn a_batch_of_changes_is_applied_in_one_call_and_changes_only_those_values(
        text in document_text(),
        picks in prop::collection::vec(
            (any::<prop::sample::Index>(), any::<prop::sample::Index>(), "[ -~]{0,8}", any::<bool>()),
            1..8,
        ),
    ) {
        let document = Document::parse("p.xml", text.into_bytes()).expect("well-formed");
        let all = elements(&document);
        // Each pick changes an attribute the element has, or adds a new one; no attribute twice.
        let mut changes: Vec<(usize, String, String)> = Vec::new();
        for (number, (element, which, value, existing)) in picks.iter().enumerate() {
            let place = element.index(all.len());
            let names: Vec<String> = document
                .attributes(*all.get(place).expect("element"))
                .map(|a| a.name.to_string())
                .collect();
            let name = if *existing && !names.is_empty() {
                which.get(&names).clone()
            } else {
                format!("added{number}")
            };
            if !changes.iter().any(|(p, n, _)| *p == place && *n == name) {
                changes.push((place, name, value.clone()));
            }
        }
        let given: Vec<(ElementId, &str, &str)> = changes
            .iter()
            .map(|(place, name, value)| (all[*place], name.as_str(), value.as_str()))
            .collect();

        let new = document.set_attributes(&given).expect("set");

        let again = Document::parse("p.xml", new).expect("still well-formed");
        let all_again = elements(&again);
        for (place, name, value) in &changes {
            let read = again.attribute(all_again[*place], name).expect("reads");
            prop_assert_eq!(read.as_deref(), Some(value.as_str()));
        }
        // Everything else is as it was: the same elements and the same other attributes.
        let mut before = shape(&document);
        let mut after = shape(&again);
        for (place, name, _) in &changes {
            for list in [&mut before, &mut after] {
                list.get_mut(*place).expect("element").2.retain(|(n, _)| n != name);
            }
        }
        prop_assert_eq!(before, after);
    }

    #[test]
    fn the_index_holds_every_element_the_generator_wrote(root in node()) {
        let mut text = String::new();
        write_node(&root, &mut text);
        let document = Document::parse("p.xml", text.into_bytes()).expect("well-formed");
        prop_assert_eq!(elements(&document).len(), count(&root));
    }
}
