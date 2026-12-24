//! Some locomotives have only an equipment record. Others have only a DCC
//! record. These tests check that we can find both types of locomotive.

use dispatchrr_equipment::{InventoryItem, ItemKeys, RecordKeys, RoadNumber};

fn item(keys: ItemKeys) -> InventoryItem {
    InventoryItem {
        keys,
        dcc_unreadable: false,
        road_name: String::new(),
        full_road_number: String::new(),
        type_name: String::new(),
        road_number: RoadNumber::with_base(""),
        label_code: None,
        needs_label_code: false,
        place: None,
        location_unknown: false,
        role: None,
        shop: None,
        out_of_service: false,
        owner: String::new(),
        color: String::new(),
        comment: String::new(),
    }
}

fn equipment_and_dcc() -> RecordKeys {
    RecordKeys::EquipmentAndDcc {
        equipment: "PHW10".to_owned(),
        dcc: "Old 10".to_owned(),
    }
}

#[test]
fn only_a_locomotive_with_one_record_is_unpaired() {
    let key = |text: &str| text.to_owned();
    let cases = [
        (
            ItemKeys::Car(RecordKeys::Equipment(key("PHW300"))),
            None,
            false,
        ),
        (ItemKeys::Car(equipment_and_dcc()), Some("Old 10"), false),
        (
            ItemKeys::Locomotive(RecordKeys::Equipment(key("PHW10"))),
            None,
            true,
        ),
        (
            ItemKeys::Locomotive(RecordKeys::Dcc(key("Old 10"))),
            Some("Old 10"),
            true,
        ),
        (
            ItemKeys::Locomotive(equipment_and_dcc()),
            Some("Old 10"),
            false,
        ),
    ];

    for (keys, dcc_key, unpaired) in cases {
        let item = item(keys);
        assert_eq!(item.dcc_key(), dcc_key);
        assert_eq!(item.is_unpaired(), unpaired);
    }
}

#[test]
fn an_item_is_not_unpaired_if_its_dcc_record_could_not_be_read() {
    let only_equipment = RecordKeys::Equipment("PHW10".to_owned());
    let cases = [
        (ItemKeys::Car(equipment_and_dcc()), Some("Old 10")),
        (ItemKeys::Locomotive(equipment_and_dcc()), Some("Old 10")),
        (ItemKeys::Locomotive(only_equipment), None),
    ];

    for (keys, dcc_key) in cases {
        let item = InventoryItem {
            dcc_unreadable: true,
            ..item(keys)
        };
        assert_eq!(item.dcc_key(), dcc_key);
        assert!(!item.is_unpaired());
    }
}
