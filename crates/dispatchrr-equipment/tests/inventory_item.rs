//! Some locomotives have only an equipment record. Others have only a DCC
//! record. These tests check that we can find both types of locomotive.

use dispatchrr_equipment::{InventoryItem, ItemKeys, RecordKeys, RoadNumber};

fn item(keys: ItemKeys) -> InventoryItem {
    InventoryItem {
        keys,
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

#[test]
fn only_a_locomotive_with_one_record_is_unpaired() {
    let key = |text: &str| text.to_owned();
    let equipment_and_dcc = RecordKeys::EquipmentAndDcc {
        equipment: key("PHW10"),
        dcc: key("Old 10"),
    };
    let not_read = RecordKeys::DccNotRead {
        equipment: key("PHW11"),
        dcc: key("Old 11"),
    };
    let cases = [
        (
            ItemKeys::Car(RecordKeys::Equipment(key("PHW300"))),
            None,
            false,
        ),
        (
            ItemKeys::Car(equipment_and_dcc.clone()),
            Some("Old 10"),
            false,
        ),
        (ItemKeys::Car(not_read.clone()), Some("Old 11"), false),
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
            ItemKeys::Locomotive(equipment_and_dcc),
            Some("Old 10"),
            false,
        ),
        (ItemKeys::Locomotive(not_read), Some("Old 11"), false),
    ];

    for (keys, dcc_key, unpaired) in cases {
        let item = item(keys);
        assert_eq!(item.dcc_key(), dcc_key);
        assert_eq!(item.is_unpaired(), unpaired);
    }
}
