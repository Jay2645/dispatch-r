//! Tests for `layout.json`.

use std::error::Error;
use std::path::Path;

use dispatchrr_server_shell::extras::layout_file::{LayoutFile, LayoutFileError, SaveMark};

const ID: &str = "3m2vhcx4n7k2e";
const SAVE_MARK: &str = "000102030405060708090a0b0c0d0e0f";

fn written() -> String {
    format!("{{\n  \"format\": 1,\n  \"id\": \"{ID}\",\n  \"save_mark\": \"{SAVE_MARK}\"\n}}\n")
}

#[test]
fn the_id_and_the_save_mark_are_written_and_read_back() {
    let layout = LayoutFile {
        id: ID.parse().unwrap(),
        save_mark: SaveMark([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]),
    };

    let json = String::from_utf8(layout.to_json().unwrap()).unwrap();
    assert_eq!(LayoutFile::path(), Path::new("dispatch-r/layout.json"));
    assert_eq!(json, written());
    assert_eq!(LayoutFile::read(json.as_bytes()).unwrap(), layout);
}

#[test]
fn a_file_in_another_format_is_refused_with_its_format() {
    let newer = br#"{ "format": 2, "id": { "home": "x" }, "colors": [] }"#;
    let error = LayoutFile::read(newer).unwrap_err();
    assert!(matches!(error, LayoutFileError::OtherFormat(2)));
    let message = error.to_string();
    assert!(message.contains("format 2"), "{message}");
}

#[test]
fn a_file_that_could_lose_something_is_refused() {
    let unknown_field = written().replace("\"id\"", "\"name\": \"Attic\",\n  \"id\"");
    let bad_id = written().replace(ID, "attic");
    let two_ids = written().replace("\"id\"", "\"id\": \"3m2vhcz6r2s2e\",\n  \"id\"");
    let no_id = written().replace("\"id\"", "\"other\"");
    let half = &written()[..written().len() / 2];

    for contents in ["", half, &unknown_field, &bad_id, &two_ids, &no_id] {
        let error = LayoutFile::read(contents.as_bytes()).unwrap_err();
        assert!(matches!(error, LayoutFileError::Json(_)), "{contents}");
        assert!(error.source().is_some(), "{contents}");
    }
}
