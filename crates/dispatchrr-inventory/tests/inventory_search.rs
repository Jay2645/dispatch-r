//! The server sends cars and locomotives to the browser as JSON. These tests
//! turn a list of items into JSON and read the JSON again. If a field is lost
//! or gets a new name in the JSON, these tests fail.

use dispatchrr_equipment::{
    CommonDetails, CommonType, InventoryItem, ItemKeys, ItemPlace, ModelDetails, NamedPlace,
    RecordKeys, RoadNumber, Role, ShopState,
};
use dispatchrr_inventory::{ItemList, LayoutPart, UnreadablePart};

const LIST_JSON: &str = r#"{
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
      "details": {
        "road_name": "PHW",
        "full_road_number": "10-0042-1",
        "model": "GP38-2",
        "owner": "Sam",
        "comment": "Runs well",
        "type_name": "Diesel",
        "common_type": "diesel",
        "color": "Red",
        "location_unknown": true,
        "out_of_service": true
      },
      "road_number": {
        "base": "10",
        "code": "0042",
        "item_number": "1",
        "copy_number": null
      },
      "label_code": "0042",
      "needs_label_code": true,
      "place": null,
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
      }
    }
  ],
  "unreadable": [
    {
      "part": "folder",
      "file": null,
      "has_older_copy": false
    },
    {
      "part": "places",
      "file": "places.txt",
      "has_older_copy": false
    },
    {
      "part": "cars",
      "file": null,
      "has_older_copy": true
    },
    {
      "part": "locomotives",
      "file": "locomotives.txt",
      "has_older_copy": false
    },
    {
      "part": "dcc_records",
      "file": null,
      "has_older_copy": false
    }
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
        road_number: RoadNumber {
            code: Some("0042".to_owned()),
            item_number: Some("1".to_owned()),
            ..RoadNumber::with_base("10")
        },
        label_code: Some("0042".to_owned()),
        needs_label_code: true,
        place: None,
        role: Some(Role::Shop),
        shop: Some(ShopState::Other(bench())),
        details: ModelDetails {
            common: CommonDetails {
                road_name: "PHW".to_owned(),
                full_road_number: "10-0042-1".to_owned(),
                model: "GP38-2".to_owned(),
                owner: "Sam".to_owned(),
                comment: "Runs well".to_owned(),
            },
            type_name: "Diesel".to_owned(),
            common_type: Some(CommonType::Diesel),
            location_unknown: true,
            out_of_service: true,
            color: "Red".to_owned(),
        },
    }
}

fn list(items: Vec<InventoryItem>) -> ItemList {
    let files = [
        (LayoutPart::Folder, None),
        (LayoutPart::Places, Some("places.txt")),
        (LayoutPart::Cars, None),
        (LayoutPart::Locomotives, Some("locomotives.txt")),
        (LayoutPart::DccRecords, None),
    ];
    let unreadable = files.map(|(part, file)| {
        let file = file.map(str::to_owned);
        let has_older_copy = part == LayoutPart::Cars;
        UnreadablePart {
            part,
            file,
            has_older_copy,
        }
    });

    ItemList {
        items: Some(items),
        unreadable: unreadable.to_vec(),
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
    let mut copy = switcher();
    copy.details.common.full_road_number = String::from("3150-1");
    copy.road_number = RoadNumber {
        copy_number: Some("1".to_owned()),
        ..RoadNumber::with_base("3150")
    };
    items.push(copy);
    let sent = list(items);

    let json = serde_json::to_string(&sent).unwrap();
    let received: ItemList = serde_json::from_str(&json).unwrap();
    assert_eq!(received, sent);
}

#[test]
fn the_format_of_the_json_stays_the_same() {
    let json = serde_json::to_string_pretty(&list(vec![switcher()])).unwrap();
    assert_eq!(json, LIST_JSON);
}
