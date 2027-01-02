//! Makes up the cars that the tests of this crate use.

use dispatchrr_equipment::{
    CommonDetails, InventoryItem, ItemKeys, ItemPlace, ModelDetails, NamedPlace, RecordKeys,
    RoadNumber,
};

/// The permanent ID of the boxcar.
pub const ID: &str = "2222222222223";

pub fn boxcar() -> InventoryItem {
    InventoryItem {
        id: ID.parse().ok(),
        keys: ItemKeys::Car(RecordKeys::Equipment("ATSF12345-0042".to_owned())),
        dcc_unreadable: false,
        road_number: RoadNumber {
            code: Some("0042".to_owned()),
            ..RoadNumber::with_base("12345")
        },
        label_code: Some("0042".to_owned()),
        needs_label_code: false,
        place: Some(in_a_case()),
        role: None,
        shop: None,
        details: ModelDetails {
            common: CommonDetails {
                road_name: "ATSF".to_owned(),
                full_road_number: "12345-0042".to_owned(),
                ..CommonDetails::default()
            },
            type_name: "Boxcar".to_owned(),
            ..ModelDetails::default()
        },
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
