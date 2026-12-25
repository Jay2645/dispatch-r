//! Tests the list of cars and locomotives that the server sends to the browser.

use dispatchrr_inventory::{ItemList, LayoutPart};

#[test]
fn a_field_that_the_browser_does_not_know_is_ignored() {
    let json = r#"{"items": [], "unreadable": ["cars"], "layout": "3lzy4tq2wsk2b"}"#;
    let list: ItemList = serde_json::from_str(json).unwrap();
    assert_eq!(list.unreadable, [LayoutPart::Cars]);
}
