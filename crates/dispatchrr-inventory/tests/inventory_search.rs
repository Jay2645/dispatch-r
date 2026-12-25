//! The server sends cars and locomotives to the browser as JSON. These tests
//! turn the results of a search into JSON and read the JSON again. If a field
//! is lost or gets a new name in the JSON, these tests fail.

use dispatchrr_equipment::{
    InventoryItem, ItemKeys, ItemPlace, NamedPlace, RecordKeys, RoadNumber, Role, ShopState,
};
use dispatchrr_inventory::{InventoryResults, InventorySearch, LayoutPart};

const RESULTS_JSON: &str = r#"{
  "search": {
    "text": "switcher",
    "still_to_label": true,
    "page": 2
  },
  "items": [
    {
      "keys": {
        "locomotive": {
          "equipment_and_dcc": {
            "equipment": "PHW10-0042-1",
            "dcc": "Old 10"
          }
        }
      },
      "dcc_unreadable": true,
      "road_name": "PHW",
      "full_road_number": "10-0042-1",
      "type_name": "Diesel",
      "road_number": {
        "base": "10",
        "code": "0042",
        "item_number": "1",
        "copy_number": null
      },
      "label_code": "0042",
      "needs_label_code": true,
      "place": null,
      "location_unknown": true,
      "role": "shop",
      "shop": {
        "other": {
          "place": {
            "key": "3s3",
            "name": "Bench"
          },
          "inside": [
            {
              "key": "3",
              "name": "Workshop"
            }
          ]
        }
      },
      "out_of_service": true,
      "owner": "Sam",
      "color": "Red",
      "comment": "Runs well"
    }
  ],
  "total": 21,
  "still_to_label": 30,
  "unreadable": [
    "folder",
    "places",
    "cars",
    "locomotives",
    "dcc_records"
  ]
}"#;

fn named(key: &str, name: &str) -> NamedPlace {
    NamedPlace {
        key: key.to_owned(),
        name: name.to_owned(),
    }
}

fn bench() -> ItemPlace {
    ItemPlace {
        place: named("3s3", "Bench"),
        inside: vec![named("3", "Workshop")],
    }
}

fn both_records() -> RecordKeys {
    RecordKeys::EquipmentAndDcc {
        equipment: "PHW10-0042-1".to_owned(),
        dcc: "Old 10".to_owned(),
    }
}

// Only `place` and `copy_number` are empty here. The first test checks that the
// JSON keeps every field. To do that, it fills in these two as well.
fn switcher() -> InventoryItem {
    InventoryItem {
        keys: ItemKeys::Locomotive(both_records()),
        dcc_unreadable: true,
        road_name: "PHW".to_owned(),
        full_road_number: "10-0042-1".to_owned(),
        type_name: "Diesel".to_owned(),
        road_number: RoadNumber {
            code: Some("0042".to_owned()),
            item_number: Some("1".to_owned()),
            ..RoadNumber::with_base("10")
        },
        label_code: Some("0042".to_owned()),
        needs_label_code: true,
        place: None,
        location_unknown: true,
        role: Some(Role::Shop),
        shop: Some(ShopState::Other(bench())),
        out_of_service: true,
        owner: "Sam".to_owned(),
        color: "Red".to_owned(),
        comment: "Runs well".to_owned(),
    }
}

fn results(items: Vec<InventoryItem>) -> InventoryResults {
    InventoryResults {
        search: InventorySearch {
            text: "switcher".to_owned(),
            still_to_label: true,
            page: 2,
        },
        items,
        total: 21,
        still_to_label: 30,
        unreadable: vec![
            LayoutPart::Folder,
            LayoutPart::Places,
            LayoutPart::Cars,
            LayoutPart::Locomotives,
            LayoutPart::DccRecords,
        ],
    }
}

#[test]
fn the_browser_gets_every_item_as_the_server_sent_it() {
    let equipment = || RecordKeys::Equipment("PHW10".to_owned());
    let dcc = || RecordKeys::Dcc("Old 10".to_owned());
    let keys = [
        ItemKeys::Car(equipment()),
        ItemKeys::Car(dcc()),
        ItemKeys::Car(both_records()),
        ItemKeys::Locomotive(equipment()),
        ItemKeys::Locomotive(dcc()),
        ItemKeys::Locomotive(both_records()),
    ];
    let shop_states = [
        None,
        Some(ShopState::Fault(bench())),
        Some(ShopState::Stage(bench())),
        Some(ShopState::Other(bench())),
    ];
    let town = ItemPlace {
        place: named("1", "Pine Hollow"),
        inside: vec![],
    };

    let mut items = Vec::from(keys.map(|keys| InventoryItem { keys, ..switcher() }));
    items.extend(shop_states.map(|shop| InventoryItem { shop, ..switcher() }));
    items.push(InventoryItem {
        place: Some(town),
        ..switcher()
    });
    items.push(InventoryItem {
        full_road_number: "3150-1".to_owned(),
        road_number: RoadNumber {
            copy_number: Some("1".to_owned()),
            ..RoadNumber::with_base("3150")
        },
        ..switcher()
    });
    let sent = results(items);

    let json = serde_json::to_string(&sent).unwrap();
    let received: InventoryResults = serde_json::from_str(&json).unwrap();
    assert_eq!(received, sent);
}

#[test]
fn the_format_of_the_json_stays_the_same() {
    let json = serde_json::to_string_pretty(&results(vec![switcher()])).unwrap();
    assert_eq!(json, RESULTS_JSON);
}

#[test]
fn a_missing_field_gets_its_default_value() {
    let search = |text: &str, still_to_label, page| InventorySearch {
        text: text.to_owned(),
        still_to_label,
        page,
    };
    let cases = [
        ("{}", search("", false, 1)),
        (r#"{"text": "PHW"}"#, search("PHW", false, 1)),
        (r#"{"still_to_label": true}"#, search("", true, 1)),
        (r#"{"page": 3}"#, search("", false, 3)),
    ];

    assert_eq!(InventorySearch::default(), cases[0].1);

    for (json, expected) in cases {
        let received: InventorySearch = serde_json::from_str(json).unwrap();
        assert_eq!(received, expected);
    }
}

#[test]
fn a_misspelled_field_is_an_error() {
    let received: Result<InventorySearch, _> = serde_json::from_str(r#"{"texts": "PHW"}"#);
    assert!(received.is_err());
}
