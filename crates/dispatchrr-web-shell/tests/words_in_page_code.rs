//! Finds the words that are typed into the code of a page.
//!
//! The test reads each `rsx!` call under `crates/*/src` with the parser of
//! [Dioxus](https://dioxuslabs.com/). It reports the text on a page, and the
//! text in the attributes that people see or hear, such as `aria_label`. The
//! file docs/process/checks.md lists the words that the test cannot find.
//!
//! Our other rules for the structure of code run in
//! [ast-grep](https://ast-grep.github.io/). To ast-grep, the inside of an
//! `rsx!` call is a plain list of words, strings, and braces. A rule there
//! cannot tell the text of a page from the name of a style.

#[path = "common/words_in_attributes.rs"]
mod words_in_attributes;

use std::error::Error;
use std::fs;
use std::path::Path;

use dioxus_rsx::{
    Attribute, AttributeName, AttributeValue, BodyNode, CallBody, HotLiteral, IfmtInput, Segment,
};
use proc_macro2::{Group, TokenStream, TokenTree};
use walkdir::WalkDir;
use words_in_attributes::ATTRIBUTES_WITH_WORDS;

/// Holds the results from one file.
#[derive(Default)]
struct Reading {
    calls: usize,
    words: Vec<String>,
}

/// Finds and reads every `rsx!` call, including a call inside another one.
fn read_tokens(tokens: TokenStream, reading: &mut Reading) -> syn::Result<()> {
    let mut before = Vec::new();

    for tree in tokens {
        if let TokenTree::Group(group) = &tree {
            read_group(&before, group, reading)?;
        }

        before.push(tree);
    }

    Ok(())
}

fn read_group(before: &[TokenTree], group: &Group, reading: &mut Reading) -> syn::Result<()> {
    if matches!(before, [.., TokenTree::Ident(name), TokenTree::Punct(mark)]
        if name == "rsx" && mark.as_char() == '!')
    {
        let call: CallBody = syn::parse2(group.stream())?;
        reading.calls += 1;
        read_nodes(&call.body.roots, false, &mut reading.words);
    }

    read_tokens(group.stream(), reading)
}

/// Reads the text and the attributes of a page. If `in_code` is true, the text
/// is part of a style or a script.
fn read_nodes(nodes: &[BodyNode], in_code: bool, words: &mut Vec<String>) {
    for node in nodes {
        match node {
            BodyNode::Text(text) if !in_code => {
                words.extend(written_words(&text.input));
            }
            BodyNode::Element(element) => {
                read_attributes(&element.raw_attributes, words);
                let name = element.name.to_string();
                let in_code = matches!(name.as_str(), "style" | "script");
                read_nodes(&element.children, in_code, words);
            }
            BodyNode::Component(component) => {
                // In Dioxus, `document::Style` and `document::Script` are
                // components. The text inside them is still code.
                let last = component.name.segments.last();
                let in_code =
                    last.is_some_and(|part| part.ident == "Style" || part.ident == "Script");
                read_nodes(&component.children.roots, in_code, words);
            }
            BodyNode::ForLoop(each) => read_nodes(&each.body.roots, in_code, words),
            BodyNode::IfChain(chain) => {
                chain.for_each_branch(&mut |body| read_nodes(&body.roots, in_code, words));
            }
            // `read_group` also searches the code inside braces for `rsx!`
            // calls.
            BodyNode::Text(_) | BodyNode::RawExpr(_) => {}
        }
    }
}

fn read_attributes(attributes: &[Attribute], words: &mut Vec<String>) {
    for attribute in attributes {
        let name = match &attribute.name {
            AttributeName::BuiltIn(name) => name.to_string().replace('_', "-"),
            AttributeName::Custom(name) => name.value(),
            AttributeName::Spread(_) => continue,
        };

        if ATTRIBUTES_WITH_WORDS.contains(&name.as_str()) {
            read_value(&attribute.value, words);
        }
    }
}

fn read_value(value: &AttributeValue, words: &mut Vec<String>) {
    match value {
        AttributeValue::AttrLiteral(HotLiteral::Fmted(text)) => {
            words.extend(written_words(text));
        }
        AttributeValue::IfExpr(chain) => {
            read_value(&chain.then_value, words);

            if let Some(other) = &chain.else_value {
                read_value(other, words);
            }
        }
        _ => {}
    }
}

/// Returns the string if it has a letter outside the `{}` placeholders.
fn written_words(text: &IfmtInput) -> Option<String> {
    let has_letter = text.segments.iter().any(|segment| {
        matches!(segment, Segment::Literal(part) if part.chars().any(char::is_alphabetic))
    });
    has_letter.then(|| text.source.value())
}

/// Reads each file and lists the words that someone typed into its page code.
/// The list shows each piece of text beside the name of its file. Skips the
/// unit tests at the end of a file.
///
/// # Errors
///
/// Fails if a file cannot be parsed or if no file has an `rsx!` call.
fn words_in_files(files: &[(String, String)]) -> Result<Vec<String>, String> {
    let mut calls = 0;
    let mut report = Vec::new();

    for (file, source) in files {
        let page = source
            .split_once("#[cfg(test)]\nmod ")
            .map_or(source.as_str(), |(page, _)| page);
        let mut reading = Reading::default();
        syn::parse_str(page)
            .and_then(|tokens| read_tokens(tokens, &mut reading))
            .map_err(|error| format!("{file}: {error}"))?;
        calls += reading.calls;
        report.extend(reading.words.iter().map(|text| format!("{file}: {text:?}")));
    }

    if calls == 0 {
        return Err("no file has an `rsx!` call".to_owned());
    }

    Ok(report)
}

/// Returns the name and the source code of every `.rs` file under
/// `crates/*/src`.
fn page_files() -> Result<Vec<(String, String)>, Box<dyn Error>> {
    let crates = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let mut files = Vec::new();

    for entry in WalkDir::new(&crates) {
        let path = entry?.into_path();
        let name = path.strip_prefix(&crates)?;
        let in_src = name.iter().nth(1).is_some_and(|folder| folder == "src");

        if in_src && name.extension().is_some_and(|end| end == "rs") {
            files.push((name.display().to_string(), fs::read_to_string(&path)?));
        }
    }

    Ok(files)
}

#[test]
fn no_page_has_words_written_into_its_code() {
    let report = words_in_files(&page_files().unwrap()).unwrap();
    assert!(
        report.is_empty(),
        "Move these words to the translation files:\n{}",
        report.join("\n")
    );
}

fn words_in_case(source: &str) -> syn::Result<Vec<String>> {
    let mut reading = Reading::default();
    read_tokens(syn::parse_str(source)?, &mut reading)?;
    Ok(reading.words)
}

#[test]
fn words_as_page_text_or_in_a_spoken_attribute_are_reported() {
    let cases: [(&str, &[&str]); 9] = [
        (r#"rsx! { p { "Repairs" } }"#, &["Repairs"]),
        (r#"rsx! { Panel { "Repairs" } }"#, &["Repairs"]),
        (r#"rsx! { for job in jobs { li { "Job" } } }"#, &["Job"]),
        (
            r#"rsx! { if view == "home" { "Home" } else if is_open { {label} } else { "Yard" } }"#,
            &["Home", "Yard"],
        ),
        (
            r#"rsx! { ul { {jobs.map(|job| rsx! { li { "Open {job}" } })} } }"#,
            &["Open {job}"],
        ),
        (
            r#"rsx! { Panel { header: rsx! { "Repairs" } } }"#,
            &["Repairs"],
        ),
        (r#"rsx! { p { aria_label: "Close" } }"#, &["Close"]),
        (r#"rsx! { p { "aria-label": "Close" } }"#, &["Close"]),
        (
            r#"rsx! { p { aria_label: if is_open { "Close" } else { "Open" } } }"#,
            &["Close", "Open"],
        ),
    ];

    for (source, words) in cases {
        assert_eq!(words_in_case(source).unwrap(), words, "{source}");
    }
}

#[test]
fn strings_that_nobody_reads_on_the_page_are_not_reported() {
    let cases = [
        r#"rsx! { p { class: "note", "data-job": "repairs", {message("shop-repairs")?} } }"#,
        r#"rsx! { p { class: if is_open { "is-open" } else { "is-closed" }, {label} } }"#,
        r#"rsx! { p { "{count} / {total}" } }"#,
        r#"rsx! { style { if dark { "p { color: white; }" } } }"#,
        r#"rsx! { script { "let open = 1;" } }"#,
        r#"rsx! { document::Style { "p { color: red; }" } }"#,
        r#"rsx! { document::Script { "let open = 1;" } }"#,
    ];

    for source in cases {
        assert_eq!(words_in_case(source).unwrap(), [""; 0], "{source}");
    }
}

// The test reads only the strings that stand in the `rsx!` code as text or as a
// value. If one of these strings is on a screen that home.rs draws, the test in
// home.rs finds it.
#[test]
fn strings_in_ordinary_code_are_not_reported() {
    let cases = [
        r#"let label = "Jobs"; rsx! { p { {label} } }"#,
        r#"rsx! { Button { label: "Save" } }"#,
        r#"rsx! { p { {format!("{n} cars")} } }"#,
        r#"rsx! { p { title: match open { true => "Close", _ => "Open" } } }"#,
    ];

    for source in cases {
        assert_eq!(words_in_case(source).unwrap(), [""; 0], "{source}");
    }
}

fn file(name: &str, source: &str) -> (String, String) {
    (name.to_owned(), source.to_owned())
}

#[test]
fn the_report_names_the_file_and_the_text() {
    let files = [
        file("yard.rs", r"fn yard() { rsx! { p { {label} } } }"),
        file("shop.rs", r#"fn shop() { rsx! { p { "Repairs" } } }"#),
    ];
    assert_eq!(
        words_in_files(&files),
        Ok(vec![r#"shop.rs: "Repairs""#.to_owned()])
    );
}

#[test]
fn a_unit_test_may_have_words() {
    let page = r"fn yard() { rsx! { p { {label} } } }";
    let test = r#"mod tests { fn page() { rsx! { "Repairs" } } }"#;
    let files = [file("yard.rs", &format!("{page}\n#[cfg(test)]\n{test}"))];
    assert_eq!(words_in_files(&files), Ok(vec![]));
}

#[test]
fn an_rsx_call_that_cannot_be_read_fails_and_names_the_file() {
    let files = [file("shop.rs", "fn shop() { rsx! { p { class: } } }")];
    let error = words_in_files(&files).unwrap_err();
    assert!(error.starts_with("shop.rs: "), "{error}");
}

#[test]
fn reading_no_rsx_call_at_all_fails() {
    let files = [file("log.rs", r#"fn log() { println!("Opened"); }"#)];

    for files in [&files[..], &[]] {
        assert!(words_in_files(files).is_err());
    }
}
