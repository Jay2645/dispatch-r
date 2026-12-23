//! Makes records for the tests in this folder.

use dispatchrr_equipment::{DccRecord, EquipmentRecord};

pub fn equipment(key: &str, road: &str, number: &str) -> EquipmentRecord {
    EquipmentRecord {
        key: key.to_owned(),
        road_name: road.to_owned(),
        road_number: number.to_owned(),
        type_name: String::new(),
        dcc_key: None,
        place: None,
        location_unknown: false,
        out_of_service: false,
        owner: String::new(),
        color: String::new(),
        comment: String::new(),
    }
}

pub fn dcc(key: &str, road: &str, number: &str) -> DccRecord {
    DccRecord {
        key: key.to_owned(),
        road_name: road.to_owned(),
        road_number: number.to_owned(),
        owner: String::new(),
        comment: String::new(),
    }
}
