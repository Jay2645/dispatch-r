//! These tests check that we can tell which locomotives are missing from
//! Operations or the roster in [JMRI](https://www.jmri.org/).

use dispatchrr_equipment::{EquipmentType, InventoryItem, ListedIn, RoadNumber};

fn item(equipment: EquipmentType, listed_in: ListedIn) -> InventoryItem {
    InventoryItem {
        equipment,
        listed_in,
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
fn a_locomotive_in_only_one_list_is_unpaired() {
    let id = "PHW 10";
    let cases = [
        (EquipmentType::Car, ListedIn::Operations, None, false),
        (EquipmentType::Locomotive, ListedIn::Operations, None, true),
        (
            EquipmentType::Locomotive,
            ListedIn::Roster(id.to_owned()),
            Some(id),
            true,
        ),
        (
            EquipmentType::Locomotive,
            ListedIn::Both(id.to_owned()),
            Some(id),
            false,
        ),
    ];

    for (equipment, listed_in, roster_id, unpaired) in cases {
        let item = item(equipment, listed_in);
        assert_eq!(item.roster_id(), roster_id);
        assert_eq!(item.is_unpaired(), unpaired);
    }
}
