//! Tests the list of cars and locomotives that the server sends to the browser.

use dispatchrr_inventory::{ItemList, LayoutPart};

#[test]
fn a_field_that_the_browser_does_not_know_is_ignored() {
    let json = r#"{"items": [], "unreadable": ["cars"], "layout": "3lzy4tq2wsk2b"}"#;
    let list: ItemList = serde_json::from_str(json).unwrap();
    assert_eq!(list.unreadable, [LayoutPart::Cars]);
}

#[test]
fn a_missing_list_is_not_an_empty_list() {
    let cases = [
        (Some(vec![]), r#"{"items":[],"unreadable":["cars"]}"#),
        (None, r#"{"items":null,"unreadable":["cars"]}"#),
    ];

    for (items, json) in cases {
        let unreadable = vec![LayoutPart::Cars];
        let list = ItemList { items, unreadable };
        assert_eq!(serde_json::to_string(&list).unwrap(), json);
        assert_eq!(serde_json::from_str::<ItemList>(json).unwrap(), list);
    }
}
