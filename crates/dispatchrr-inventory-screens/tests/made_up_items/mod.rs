//! Makes up the cars that the tests of this crate use.

use dispatchrr_equipment::{
    InventoryItem, ItemKeys, ItemPlace, NamedPlace, RecordKeys, RoadNumber,
};

pub fn boxcar() -> InventoryItem {
    InventoryItem {
        keys: ItemKeys::Car(RecordKeys::Equipment("ATSF12345-0042".to_owned())),
        dcc_unreadable: false,
        road_name: "ATSF".to_owned(),
        full_road_number: "12345-0042".to_owned(),
        type_name: "Boxcar".to_owned(),
        road_number: RoadNumber {
            code: Some("0042".to_owned()),
            ..RoadNumber::with_base("12345")
        },
        label_code: Some("0042".to_owned()),
        needs_label_code: false,
        place: Some(in_a_case()),
        location_unknown: false,
        role: None,
        shop: None,
        out_of_service: false,
        owner: String::new(),
        color: String::new(),
        comment: String::new(),
    }
}

pub fn in_a_case() -> ItemPlace {
    ItemPlace {
        place: named("Case A1"),
        inside: vec![named("Shelf 2"), named("Bookcase")],
    }
}

pub fn named(name: &str) -> NamedPlace {
    NamedPlace {
        key: name.to_owned(),
        name: name.to_owned(),
    }
}
