//! The tests in this folder use these functions to create made-up cars,
//! locomotives, and DCC records.

use dispatchrr_equipment::{DccRecord, EquipmentRecord, ModelDetails};

pub fn equipment(key: &str, road: &str, number: &str) -> EquipmentRecord {
    EquipmentRecord {
        key: key.to_owned(),
        dcc_key: None,
        place: None,
        details: ModelDetails {
            road_name: road.to_owned(),
            full_road_number: number.to_owned(),
            ..ModelDetails::default()
        },
    }
}

pub fn dcc(key: &str, road: &str, number: &str) -> DccRecord {
    DccRecord {
        key: key.to_owned(),
        road_name: road.to_owned(),
        road_number: number.to_owned(),
        model: String::new(),
        owner: String::new(),
        comment: String::new(),
    }
}
