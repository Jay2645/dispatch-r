//! Tests the list of cars and locomotives that the server sends to the browser.

use dispatchrr_equipment::CommonType;
use dispatchrr_inventory::{ItemList, LayoutPart, UnreadablePart};

fn damaged_cars() -> UnreadablePart {
    UnreadablePart {
        part: LayoutPart::Cars,
        file: Some("cars.txt".to_owned()),
        has_older_copy: true,
    }
}

#[test]
fn a_field_that_the_browser_does_not_know_is_ignored() {
    let json = r#"{
        "items": [],
        "unreadable": [{"part": "cars", "file": "cars.txt", "has_older_copy": true, "line": 7}],
        "layout": "3lzy4tq2wsk2b"
    }"#;
    let list: ItemList = serde_json::from_str(json).unwrap();
    assert_eq!(list.unreadable, [damaged_cars()]);
}

// The screen check on a pull request has no real server. The page there
// downloads `made-up-list.json` as its list.
#[test]
fn the_list_for_the_screen_check_can_be_read() {
    let list: ItemList = serde_json::from_str(include_str!("made-up-list.json")).unwrap();
    let items = list.items.unwrap();
    let types: Vec<_> = items.iter().map(|item| item.details.common_type).collect();
    let expected = [CommonType::Boxcar, CommonType::Hopper, CommonType::Diesel];
    assert_eq!(types, expected.map(Some));
}

#[test]
fn a_missing_list_is_not_an_empty_list() {
    let cases = [
        (
            Some(vec![]),
            r#"{"items":[],"unreadable":[{"part":"cars","file":"cars.txt","has_older_copy":true}]}"#,
        ),
        (
            None,
            r#"{"items":null,"unreadable":[{"part":"cars","file":"cars.txt","has_older_copy":true}]}"#,
        ),
    ];

    for (items, json) in cases {
        let unreadable = vec![damaged_cars()];
        let list = ItemList { items, unreadable };
        assert_eq!(serde_json::to_string(&list).unwrap(), json);
        assert_eq!(serde_json::from_str::<ItemList>(json).unwrap(), list);
    }
}
